use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use crate::backup::{ADVANCED_KEY_SLOTS, DKS_SLOTS};
use crate::device::{find_config_interface, in_bootloader, Mad68, OpenOptions, RapidTrigger};
use crate::devices;
use crate::features::{
    AdvancedKey, BoxLight, DeadBand, Dks, KeyboardFeature, LightInfo, MacroStep, TapDance,
};
use crate::keycodes::label;
use crate::paths::onboard_path;
use crate::profile::{available_profiles, Profile};
use crate::protocol::{KNOWN_PROTOCOL_VERSION, MATRIX_COLS, MATRIX_ROWS, TOTAL_KEYS, VENDOR_ID};
use crate::version::app_identity;

const NOISE_FLOOR: i32 = 25;
const ASSUMED_RANGE: i32 = 500;
const FULL_TRAVEL_RAW: f32 = 350.0;
const FOCUS_BURST: usize = 12;
const FOCUS_TRACE_LEN: usize = 160;

/// Sweep interval while the window is visible but another app has the keyboard.
const BACKGROUND_INTERVAL: Duration = Duration::from_millis(150);
/// While nothing live is on screen: how often to look again, and how often to
/// make sure the keyboard is still there.
const IDLE_WAIT: Duration = Duration::from_millis(250);
const IDLE_HEARTBEAT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pace {
    Live,
    Background,
    Idle,
}

fn pace_for(hwnd: isize, live_view: bool) -> Pace {
    if !live_view {
        return Pace::Idle;
    }
    #[cfg(windows)]
    if hwnd != 0 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, IsIconic, IsWindowVisible,
        };
        let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
        // SAFETY: these only query window state and tolerate a stale handle.
        unsafe {
            if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
                return Pace::Idle;
            }
            if GetForegroundWindow() != hwnd {
                return Pace::Background;
            }
        }
    }
    let _ = hwnd;
    Pace::Live
}

/// What the board shows for a reading; resting-key noise counts as nothing.
fn shown_travel(mm: f32) -> u16 {
    if mm < 0.1 {
        0
    } else {
        (mm * 100.0).round() as u16
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OnboardState {
    pub profile: Option<String>,
    pub committed_utc: Option<String>,
}

pub fn read_onboard() -> OnboardState {
    let p = onboard_path();
    let Ok(raw) = std::fs::read_to_string(p) else {
        return OnboardState::default();
    };
    let stripped = raw.trim_start_matches('\u{feff}');
    serde_json::from_str(stripped).unwrap_or_default()
}

pub fn write_onboard(name: &str) -> OnboardState {
    let state = OnboardState {
        profile: Some(name.to_string()),
        committed_utc: Some(Utc::now().to_rfc3339()),
    };
    let p = onboard_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(&state) {
        let _ = std::fs::write(p, text);
    }
    state
}

#[derive(Debug, Clone)]
pub struct KeyTelemetry {
    pub i: usize,
    pub row: usize,
    pub col: usize,
    pub name: String,
    pub adc: u16,
    pub rest: u16,
    pub delta: i32,
    pub trip: u16,
    pub travel: f32,
    pub mm: f32,
    pub src: &'static str,
    pub cal: bool,
}

#[derive(Debug, Clone)]
pub struct FocusSample {
    pub row: usize,
    pub col: usize,
    pub mm: f32,
    pub trace: Vec<f32>,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub keys: Vec<KeyTelemetry>,
    pub calibrated: usize,
    pub total: usize,
    pub sample_hz: f32,
    pub samples: u64,
    pub active_profile: Option<String>,
    pub profiles: Vec<String>,
    pub error: Option<String>,
    pub sweep_ms: f32,
    pub connected: bool,
    pub focus: Option<FocusSample>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            calibrated: 0,
            total: TOTAL_KEYS,
            sample_hz: 0.0,
            samples: 0,
            active_profile: None,
            profiles: Vec::new(),
            error: None,
            sweep_ms: 0.0,
            connected: false,
            focus: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyCell {
    pub kc: u16,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct Capabilities {
    pub light: bool,
    pub box_light: bool,
    pub dead_band: bool,
    pub feature: bool,
    pub advanced_keys: bool,
    pub dks: bool,
    pub macros: bool,
    pub key_colors: bool,
}

#[derive(Debug, Clone)]
pub struct FullConfig {
    pub actuation: Vec<f32>,
    pub rapid_trigger: Vec<RapidTrigger>,
    pub key_colors: Vec<[u8; 3]>,
    pub light: Option<LightInfo>,
    pub box_light: Option<BoxLight>,
    pub dead_band: Option<DeadBand>,
    pub feature: Option<KeyboardFeature>,
    pub game_mode: u8,
    pub bottom_optimize: u8,
    pub layers: Vec<Vec<Vec<KeyCell>>>,
    pub advanced_keys: Vec<AdvancedKey>,
    pub dks: Vec<Dks>,
    pub tap_dance: Vec<TapDance>,
    pub macros: Vec<Vec<MacroStep>>,
    pub protocol_version: u16,
    pub protocol_version_known: bool,
    pub macro_count: u8,
    pub macro_buffer_size: u16,
    pub board: String,
    pub product_id: u16,
    pub rows: usize,
    pub cols: usize,
    pub matrix_layers: usize,
    pub total_keys: usize,
    pub form_factor: &'static str,
    pub board_verified: bool,
    pub populated: Vec<bool>,
    pub writes_allowed: bool,
    pub board_unlocked: bool,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone)]
pub struct DeviceIdentity {
    pub present: bool,
    pub bootloader: bool,
    pub reason: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub board: Option<String>,
    pub rows: usize,
    pub cols: usize,
    pub layers: usize,
    pub total_keys: usize,
    pub form_factor: &'static str,
    pub known_board: bool,
    pub verified_board: bool,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub serial: Option<String>,
    pub supported_boards: usize,
}

pub fn device_identity() -> DeviceIdentity {
    match find_config_interface(None) {
        Ok(iface) => {
            let pid = iface.product_id;
            let spec = devices::describe(pid);
            DeviceIdentity {
                present: true,
                bootloader: false,
                reason: String::new(),
                vendor_id: VENDOR_ID,
                product_id: pid,
                board: Some(spec.name.clone()),
                rows: spec.rows,
                cols: spec.cols,
                layers: spec.layers,
                total_keys: spec.total_keys(),
                form_factor: spec.form_factor(),
                known_board: devices::is_known_pid(pid),
                verified_board: spec.verified,
                product: iface.product_string,
                manufacturer: iface.manufacturer_string,
                serial: iface.serial_number,
                supported_boards: devices::board_count(),
            }
        }
        Err(reason) => DeviceIdentity {
            present: false,
            bootloader: in_bootloader(),
            reason,
            vendor_id: VENDOR_ID,
            product_id: 0,
            board: None,
            rows: MATRIX_ROWS,
            cols: MATRIX_COLS,
            layers: 4,
            total_keys: TOTAL_KEYS,
            form_factor: "65",
            known_board: false,
            verified_board: false,
            product: None,
            manufacturer: None,
            serial: None,
            supported_boards: devices::board_count(),
        },
    }
}

pub fn read_full_config(kb: &mut Mad68) -> Result<FullConfig, String> {
    let keymap = kb.read_keymap()?;
    let rows = kb.matrix_rows();
    let cols = kb.matrix_cols();
    let layer_cnt = kb.layer_count_spec();

    let mut layers = Vec::with_capacity(layer_cnt);
    for layer in 0..layer_cnt {
        let mut row_out = Vec::with_capacity(rows);
        for r in 0..rows {
            let mut cells = Vec::with_capacity(cols);
            for c in 0..cols {
                let off = ((layer * rows + r) * cols + c) * 2;
                let kc = if off + 1 < keymap.len() {
                    u16::from_be_bytes([keymap[off], keymap[off + 1]])
                } else {
                    0
                };
                cells.push(KeyCell {
                    kc,
                    name: label(kc),
                });
            }
            row_out.push(cells);
        }
        layers.push(row_out);
    }

    let mut advanced_keys = Vec::new();
    let mut adv_ok = true;
    for i in 0..ADVANCED_KEY_SLOTS {
        match kb.read_advanced_key(i as u8) {
            Ok(ak) => {
                if ak.is_active() {
                    advanced_keys.push(ak);
                }
            }
            Err(_) => {
                if i == 0 {
                    adv_ok = false;
                }
                break;
            }
        }
    }

    let mut dks = Vec::new();
    let mut dks_ok = true;
    for i in 0..DKS_SLOTS {
        match kb.read_dks(i as u8) {
            Ok(d) => {
                if !d.is_empty() {
                    dks.push(d);
                }
            }
            Err(_) => {
                if i == 0 {
                    dks_ok = false;
                }
                break;
            }
        }
    }

    let mut tap_dance = Vec::new();
    for i in 0..16 {
        match kb.read_tap_dance(i as u8) {
            Ok(td) => {
                if td.is_active() {
                    tap_dance.push(td);
                }
            }
            Err(_) => break,
        }
    }

    let (macros, macros_ok) = match kb.read_macro_steps() {
        Ok(m) => (m, true),
        Err(_) => (Vec::new(), false),
    };

    let proto_version = kb.protocol_version().unwrap_or(0);
    let key_colors = kb.read_all_key_colors().unwrap_or_default();
    let light = kb.read_light_info().ok();
    let box_light = kb.read_box_light().ok();
    let dead_band = kb.read_dead_band().ok();
    let feature = kb.read_feature().ok();
    let game_mode = kb.read_game_mode().unwrap_or(0);
    let bottom_optimize = kb.read_bottom_optimize().unwrap_or(0);
    let actuation = kb.read_actuation_bulk(0, None)?;
    let rapid_trigger = kb.read_rapid_trigger_bulk(0, None)?;
    let populated = kb.populated_mask();
    let spec = kb.spec.clone();

    let caps = Capabilities {
        light: light.is_some(),
        box_light: box_light.is_some(),
        dead_band: dead_band.is_some(),
        feature: feature.is_some(),
        advanced_keys: adv_ok,
        dks: dks_ok,
        macros: macros_ok,
        key_colors: !key_colors.is_empty(),
    };

    Ok(FullConfig {
        actuation,
        rapid_trigger,
        key_colors,
        light,
        box_light,
        dead_band,
        feature,
        game_mode,
        bottom_optimize,
        layers,
        advanced_keys,
        dks,
        tap_dance,
        macros,
        protocol_version: proto_version,
        protocol_version_known: proto_version == KNOWN_PROTOCOL_VERSION,
        macro_count: kb.macro_count().unwrap_or(0),
        macro_buffer_size: kb.macro_buffer_size().unwrap_or(0),
        board: spec.name.clone(),
        product_id: spec.product_id,
        rows: spec.rows,
        cols: spec.cols,
        matrix_layers: spec.layers,
        total_keys: spec.total_keys(),
        form_factor: spec.form_factor(),
        board_verified: spec.verified,
        populated,
        writes_allowed: kb.writes_allowed(),
        board_unlocked: devices::is_unlocked(spec.product_id),
        capabilities: caps,
    })
}

#[derive(Debug, Clone)]
pub struct KeymapOverview {
    pub same: Vec<String>,
    pub differs: Vec<String>,
    pub no_keymap: Vec<String>,
    pub has_keymap: bool,
    pub matches: bool,
    pub keys_differ: usize,
    pub incompatible: bool,
    pub reason: String,
}

pub fn keymap_overview(profile_dir: &Path, kb: &Mad68, name: &str) -> Result<KeymapOverview, String> {
    let live = kb.read_keymap()?;
    let live_hex = hex::encode(&live);

    let mut same = Vec::new();
    let mut differs = Vec::new();
    let mut no_keymap = Vec::new();

    for pname in available_profiles(profile_dir) {
        let path = profile_dir.join(format!("{pname}.json"));
        let Ok(prof) = Profile::load(&path) else {
            continue;
        };
        match prof.keymap_hex {
            None => no_keymap.push(pname),
            Some(ref stored) if stored == &live_hex => same.push(pname),
            Some(_) => differs.push(pname),
        }
    }

    let mut out = KeymapOverview {
        same,
        differs,
        no_keymap,
        has_keymap: false,
        matches: true,
        keys_differ: 0,
        incompatible: false,
        reason: String::new(),
    };

    if !name.is_empty() {
        let dest = profile_dir.join(format!("{name}.json"));
        if let Ok(prof) = Profile::load(&dest) {
            let st = prof.keymap_status(kb);
            out.has_keymap = st.has_keymap;
            out.matches = st.matches;
            out.keys_differ = st.keys_differ;
            out.incompatible = st.incompatible;
            out.reason = st.reason;
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize)]
pub struct WriteProbeResult {
    pub ran: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_mm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrote_mm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_back_mm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_ok: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restored: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restored_mm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restore_error: Option<String>,
}

pub fn run_write_probe(kb: &Mad68) -> WriteProbeResult {
    let mut res = WriteProbeResult {
        ran: true,
        original_mm: None,
        wrote_mm: None,
        read_back_mm: None,
        match_ok: None,
        restored: None,
        restored_mm: None,
        error: None,
        restore_error: None,
    };

    let original = match kb.read_actuation_bulk(0, Some(1)) {
        Ok(v) if !v.is_empty() => v[0],
        Ok(_) => {
            res.error = Some("empty actuation read".into());
            res.match_ok = Some(false);
            return res;
        }
        Err(e) => {
            res.error = Some(e);
            res.match_ok = Some(false);
            return res;
        }
    };

    let target = if (original - 1.50).abs() > 0.10 { 1.50 } else { 2.20 };
    res.original_mm = Some((original * 1000.0).round() / 1000.0);
    res.wrote_mm = Some(target);

    if let Err(e) = kb.write_actuation_bulk(&[target], 0, crate::protocol::FlashOp::Normal) {
        res.error = Some(e);
        res.match_ok = Some(false);
    } else {
        match kb.read_actuation_bulk(0, Some(1)) {
            Ok(rb) if !rb.is_empty() => {
                let readback = rb[0];
                res.read_back_mm = Some((readback * 1000.0).round() / 1000.0);
                res.match_ok = Some((readback - target).abs() <= 0.05);
            }
            Ok(_) => {
                res.error = Some("empty readback".into());
                res.match_ok = Some(false);
            }
            Err(e) => {
                res.error = Some(e);
                res.match_ok = Some(false);
            }
        }
    }

    // Always restore original
    if let Err(e) = kb.write_actuation_bulk(&[original], 0, crate::protocol::FlashOp::Normal) {
        res.restored = Some(false);
        res.restore_error = Some(e);
    } else if let Ok(rb) = kb.read_actuation_bulk(0, Some(1)) {
        if let Some(&rmm) = rb.first() {
            res.restored_mm = Some((rmm * 1000.0).round() / 1000.0);
            res.restored = Some((rmm - original).abs() <= 0.05);
        }
    }
    res
}

#[derive(Debug, Clone)]
pub struct DiagnosticReportBundle {
    pub path: PathBuf,
    pub pretty_json: String,
    pub issue_url: String,
    pub registry_name: String,
    pub vendor_id: String,
    pub product_id: String,
    pub protocol_version: u16,
    pub write_probe: WriteProbeResult,
}

pub fn build_and_save_diagnostic_report(
    kb: &mut Mad68,
    reports_dir: &Path,
    with_write_probe: bool,
) -> Result<DiagnosticReportBundle, String> {
    let spec = kb.spec.clone();
    let proto_ver = kb.protocol_version().unwrap_or(0);
    let layer_cnt = kb.layer_count().unwrap_or(0);
    let macro_cnt = kb.macro_count().unwrap_or(0);
    let macro_buf = kb.macro_buffer_size().unwrap_or(0);

    let act_len = kb.read_actuation_bulk(0, None).map(|v| v.len()).unwrap_or(0);
    let rt_len = kb.read_rapid_trigger_bulk(0, None).map(|v| v.len()).unwrap_or(0);
    let kc_len = kb.read_all_key_colors().map(|v| v.len()).unwrap_or(0);
    let pop_mask: String = kb
        .populated_mask()
        .into_iter()
        .map(|b| if b { '1' } else { '0' })
        .collect();

    let mut probes = BTreeMap::new();
    for (name, res) in kb.iter_probe_reads() {
        match res {
            Ok(bytes) => {
                probes.insert(
                    name.to_string(),
                    serde_json::json!({ "ok": true, "hex": hex::encode(bytes) }),
                );
            }
            Err(err) => {
                probes.insert(
                    name.to_string(),
                    serde_json::json!({ "ok": false, "error": err }),
                );
            }
        }
    }

    let write_probe = if with_write_probe {
        let probe_kb = Mad68::open(OpenOptions {
            writes: true,
            allow_unverified: true,
            ..Default::default()
        })?;
        run_write_probe(&probe_kb)
    } else {
        WriteProbeResult {
            ran: false,
            original_mm: None,
            wrote_mm: None,
            read_back_mm: None,
            match_ok: None,
            restored: None,
            restored_mm: None,
            error: None,
            restore_error: None,
        }
    };

    let app_id = app_identity();
    let vid_str = format!("{:#06x}", VENDOR_ID);
    let pid_str = format!("{:#06x}", spec.product_id);

    let report_json = serde_json::json!({
        "report_version": 1,
        "app_version": app_id.version,
        "generated_utc": Utc::now().to_rfc3339(),
        "driver_known_protocol": KNOWN_PROTOCOL_VERSION,
        "device": {
            "vendor_id": vid_str,
            "product_id": pid_str,
            "registry_name": spec.name,
            "in_registry": devices::is_known_pid(spec.product_id),
            "verified": spec.verified,
            "rows": spec.rows,
            "cols": spec.cols,
            "layers": spec.layers,
            "product_string": kb.info.product_string,
            "manufacturer_string": kb.info.manufacturer_string,
            "release_number": kb.info.release_number,
            "interface_number": kb.info.interface_number,
            "usage_page": kb.info.usage_page,
            "usage": kb.info.usage,
        },
        "firmware": {
            "protocol_version": proto_ver,
            "layer_count": layer_cnt,
            "macro_count": macro_cnt,
            "macro_buffer_size": macro_buf,
        },
        "geometry_readback": {
            "actuation_len": act_len,
            "rapid_trigger_len": rt_len,
            "key_colors_len": kc_len,
            "populated_mask": pop_mask,
        },
        "probes": probes,
        "write_probe": write_probe,
    });

    std::fs::create_dir_all(reports_dir).map_err(|e| e.to_string())?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = reports_dir.join(format!("openmad-rs-report-{pid_str}-{stamp}.json"));
    let pretty_json = serde_json::to_string_pretty(&report_json).map_err(|e| e.to_string())?;
    std::fs::write(&dest, &pretty_json).map_err(|e| e.to_string())?;

    let probe_summary = if !write_probe.ran {
        "not run (read-only report)".to_string()
    } else if let Some(ref e) = write_probe.error {
        format!("FAILED - {e}")
    } else if write_probe.match_ok == Some(true) {
        format!(
            "PASSED - wrote {:?} mm, read back {:?} mm",
            write_probe.wrote_mm.unwrap_or(0.0),
            write_probe.read_back_mm.unwrap_or(0.0)
        )
    } else {
        format!(
            "MISMATCH - wrote {:?} mm, read back {:?} mm",
            write_probe.wrote_mm.unwrap_or(0.0),
            write_probe.read_back_mm.unwrap_or(0.0)
        )
    };

    let title = format!("Board report: {} ({})", spec.name, pid_str);
    let body = format!(
        "Board: **{}**\n\
         VID:PID: `{}:{}`\n\
         In registry: {}  ·  Verified: {}\n\
         Matrix: {} x {}, {} layers\n\
         Protocol version: **{}** (driver built against {})\n\
         Readback lengths: actuation={}, rt={}, colours={}\n\
         Write test: {}\n\
         openmad-rs {}\n\n\
         ---\n\n\
         Please attach the JSON file the app just saved (drag it into this box).\n\n\
         Anything odd on screen? Keys drawn in the wrong place, values that look wrong, panels that are empty:\n\n",
        spec.name,
        vid_str,
        pid_str,
        devices::is_known_pid(spec.product_id),
        spec.verified,
        spec.rows,
        spec.cols,
        spec.layers,
        proto_ver,
        KNOWN_PROTOCOL_VERSION,
        act_len,
        rt_len,
        kc_len,
        probe_summary,
        app_id.version,
    );
    let issue_url = format!(
        "https://github.com/{}/issues/new?title={}&body={}&labels={}",
        app_id.repo,
        urlencoding::encode(&title),
        urlencoding::encode(&body),
        urlencoding::encode("board report")
    );

    Ok(DiagnosticReportBundle {
        path: dest,
        pretty_json,
        issue_url,
        registry_name: spec.name,
        vendor_id: vid_str,
        product_id: pid_str,
        protocol_version: proto_ver,
        write_probe,
    })
}

/// A queued device operation. It is always called exactly once: with the open
/// keyboard, or with the reason there is none, so no caller is left waiting.
type JobFn = Box<dyn FnOnce(Result<&mut Mad68, String>) + Send>;

pub struct Sampler {
    profile_dir: PathBuf,
    interval: Duration,
    stop: Arc<AtomicBool>,
    snapshot: Arc<Mutex<Snapshot>>,
    focus: Arc<Mutex<Option<(usize, usize)>>>,
    focus_trace: Arc<Mutex<Vec<f32>>>,
    active_profile: Arc<Mutex<Option<String>>>,
    reset_flag: Arc<AtomicBool>,
    job_tx: mpsc::Sender<JobFn>,
    job_rx: Arc<Mutex<mpsc::Receiver<JobFn>>>,
    repaint_cb: Arc<Mutex<Option<Box<dyn Fn() + Send + Sync>>>>,
    window: AtomicIsize,
    live_view: AtomicBool,
}

impl Sampler {
    pub fn new(profile_dir: PathBuf, interval_secs: f32) -> Self {
        let (job_tx, job_rx) = mpsc::channel();
        Self {
            profile_dir,
            interval: Duration::from_secs_f32(interval_secs.max(0.005)),
            stop: Arc::new(AtomicBool::new(false)),
            snapshot: Arc::new(Mutex::new(Snapshot::default())),
            focus: Arc::new(Mutex::new(None)),
            focus_trace: Arc::new(Mutex::new(Vec::new())),
            active_profile: Arc::new(Mutex::new(None)),
            reset_flag: Arc::new(AtomicBool::new(false)),
            job_tx,
            job_rx: Arc::new(Mutex::new(job_rx)),
            repaint_cb: Arc::new(Mutex::new(None)),
            window: AtomicIsize::new(0),
            live_view: AtomicBool::new(true),
        }
    }

    pub fn set_repaint_callback<F: Fn() + Send + Sync + 'static>(&self, cb: F) {
        *self.repaint_cb.lock().unwrap() = Some(Box::new(cb));
    }

    /// The app window, so sampling can slow down when it is not being looked at.
    pub fn set_window(&self, hwnd: isize) {
        self.window.store(hwnd, Ordering::Relaxed);
    }

    /// Whether the current page draws live key travel.
    pub fn set_live_view(&self, live: bool) {
        self.live_view.store(live, Ordering::Relaxed);
    }

    pub fn start(self: &Arc<Self>) {
        let me = Arc::clone(self);
        std::thread::Builder::new()
            .name("mad68-sampler".into())
            .spawn(move || me.run())
            .expect("spawn sampler thread");
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.lock().unwrap().clone()
    }

    pub fn set_focus(&self, pos: Option<(usize, usize)>) {
        *self.focus.lock().unwrap() = pos;
        self.focus_trace.lock().unwrap().clear();
    }

    pub fn set_active_profile(&self, name: Option<String>) {
        *self.active_profile.lock().unwrap() = name;
    }

    pub fn reset_ranges(&self) {
        self.reset_flag.store(true, Ordering::Relaxed);
    }

    pub fn submit<T, F>(&self, f: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce(&mut Mad68) -> Result<T, String> + Send + 'static,
    {
        let (tx, rx) = mpsc::sync_channel::<Result<T, String>>(1);
        let job: JobFn = Box::new(move |kb| {
            let _ = tx.send(kb.and_then(f));
        });
        self.job_tx
            .send(job)
            .map_err(|_| "device thread stopped".to_string())?;
        rx.recv_timeout(Duration::from_secs(30))
            .map_err(|_| "device thread did not respond".to_string())?
    }

    pub fn submit_async<T, F, C>(&self, f: F, on_done: C)
    where
        T: Send + 'static,
        F: FnOnce(&mut Mad68) -> Result<T, String> + Send + 'static,
        C: FnOnce(Result<T, String>) + Send + 'static,
    {
        let job: JobFn = Box::new(move |kb| on_done(kb.and_then(f)));
        if let Err(mpsc::SendError(job)) = self.job_tx.send(job) {
            job(Err("device unavailable".into()));
        }
    }

    fn drain_jobs(&self, kb: &mut Mad68) {
        let mut ran = false;
        {
            let rx = self.job_rx.lock().unwrap();
            while let Ok(job) = rx.try_recv() {
                job(Ok(&mut *kb));
                ran = true;
            }
        }
        if ran {
            self.notify_ui();
        }
    }

    /// Sleeps for `timeout`, or less if a job arrives, which is then run.
    fn wait_for_job(&self, kb: &mut Mad68, timeout: Duration) {
        let job = self.job_rx.lock().unwrap().recv_timeout(timeout);
        if let Ok(job) = job {
            job(Ok(&mut *kb));
            self.drain_jobs(kb);
            self.notify_ui();
        }
    }

    fn fail_pending_jobs(&self, reason: &str) {
        let mut ran = false;
        {
            let rx = self.job_rx.lock().unwrap();
            while let Ok(job) = rx.try_recv() {
                job(Err(format!("device unavailable: {reason}")));
                ran = true;
            }
        }
        if ran {
            self.notify_ui();
        }
    }

    fn detect_active_profile(&self, kb: &mut Mad68) -> Option<String> {
        for name in available_profiles(&self.profile_dir) {
            let p = self.profile_dir.join(format!("{name}.json"));
            if let Ok(prof) = Profile::load(&p) {
                if let Ok(plan) = prof.plan(kb, false) {
                    if plan.is_empty() {
                        return Some(name);
                    }
                }
            }
        }
        None
    }

    fn notify_ui(&self) {
        if let Some(ref cb) = *self.repaint_cb.lock().unwrap() {
            cb();
        }
    }

    fn run(&self) {
        let mut backoff_secs = 1u64;
        while !self.stop.load(Ordering::Relaxed) {
            let session = Mad68::open(OpenOptions {
                writes: true,
                ..Default::default()
            })
            .and_then(|mut kb| {
                if self.active_profile.lock().unwrap().is_none() {
                    let detected = self.detect_active_profile(&mut kb);
                    if detected.is_some() {
                        *self.active_profile.lock().unwrap() = detected;
                    }
                }
                self.sample_loop(&mut kb, &mut backoff_secs)
            });

            // Covers both "could not open" and "stopped answering mid-session".
            if let Err(err) = session {
                {
                    let mut snap = self.snapshot.lock().unwrap();
                    *snap = Snapshot {
                        error: Some(err.clone()),
                        connected: false,
                        profiles: available_profiles(&self.profile_dir),
                        active_profile: self.active_profile.lock().unwrap().clone(),
                        ..Default::default()
                    };
                }
                self.fail_pending_jobs(&err);
                self.notify_ui();
                let sleep_for = Duration::from_secs(backoff_secs);
                let start = Instant::now();
                while !self.stop.load(Ordering::Relaxed) && start.elapsed() < sleep_for {
                    self.fail_pending_jobs(&err);
                    std::thread::sleep(Duration::from_millis(100));
                }
                backoff_secs = (backoff_secs * 2).min(10);
            }
        }
    }

    fn sample_loop(&self, kb: &mut Mad68, backoff_secs: &mut u64) -> Result<(), String> {
        let rows = kb.matrix_rows();
        let cols = kb.matrix_cols();
        let total = kb.total_keys();

        let keymap = kb.read_keymap()?;
        let mut names = Vec::with_capacity(total);
        for r in 0..rows {
            for c in 0..cols {
                let off = (r * cols + c) * 2;
                let kc = if off + 1 < keymap.len() {
                    u16::from_be_bytes([keymap[off], keymap[off + 1]])
                } else {
                    0
                };
                names.push(label(kc));
            }
        }
        let calibration = kb.read_calibration_status().unwrap_or_else(|_| vec![1; total]);
        let mut baseline: Vec<u16> = Vec::new();
        let mut observed_range: Vec<i32> = Vec::new();

        let mut count: u64 = 0;
        let mut window_start = Instant::now();
        let mut window_count: u64 = 0;
        let mut hz: f32 = 0.0;
        let mut profiles = available_profiles(&self.profile_dir);
        // What was last announced, so the UI only repaints for visible changes.
        let mut shown: Vec<u16> = Vec::new();
        let mut shown_meta: (u32, Option<String>) = (0, None);
        let mut last_focus_shown = u16::MAX;
        let mut idle = false;
        let mut last_heartbeat = Instant::now();

        while !self.stop.load(Ordering::Relaxed) {
            self.drain_jobs(kb);

            // The first sweep always runs: it is how the UI learns it is connected.
            let pace = if count == 0 {
                Pace::Live
            } else {
                pace_for(
                    self.window.load(Ordering::Relaxed),
                    self.live_view.load(Ordering::Relaxed),
                )
            };
            if pace == Pace::Idle {
                if !idle {
                    idle = true;
                    last_heartbeat = Instant::now();
                    {
                        let mut snap = self.snapshot.lock().unwrap();
                        snap.sample_hz = 0.0;
                        snap.focus = None;
                        for key in &mut snap.keys {
                            key.travel = 0.0;
                            key.mm = 0.0;
                        }
                    }
                    shown.clear();
                    self.notify_ui();
                }
                if last_heartbeat.elapsed() >= IDLE_HEARTBEAT {
                    // One small read, so an unplugged keyboard is still noticed.
                    kb.read_trip_mm(0, 0)?;
                    last_heartbeat = Instant::now();
                }
                self.wait_for_job(kb, IDLE_WAIT);
                continue;
            }
            if idle {
                idle = false;
                window_start = Instant::now();
                window_count = 0;
            }

            if self.reset_flag.swap(false, Ordering::Relaxed) {
                baseline.clear();
                observed_range.clear();
            }

            let focus_pos = *self.focus.lock().unwrap();
            if let Some((fr, fc)) = focus_pos.filter(|_| pace == Pace::Live) {
                let mut moving = false;
                let mut last_mm = None;
                for _ in 0..FOCUS_BURST {
                    if self.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let Ok(mm) = kb.read_trip_mm(fr as u8, fc as u8) else {
                        break;
                    };
                    last_mm = Some(mm);
                    let mut tr = self.focus_trace.lock().unwrap();
                    tr.push(mm);
                    if tr.len() > FOCUS_TRACE_LEN {
                        let excess = tr.len() - FOCUS_TRACE_LEN;
                        tr.drain(0..excess);
                    }
                    drop(tr);
                    self.drain_jobs(kb);
                }
                if let Some(mm) = last_mm {
                    let trace = self.focus_trace.lock().unwrap().clone();
                    // Redraw while the reading visibly moves or the trace is still
                    // scrolling; resting-key noise is not movement.
                    let now = shown_travel(mm);
                    moving |= now != last_focus_shown
                        || trace.iter().any(|&v| shown_travel(v) != now);
                    last_focus_shown = now;
                    self.snapshot.lock().unwrap().focus = Some(FocusSample {
                        row: fr,
                        col: fc,
                        mm,
                        trace,
                    });
                    if moving {
                        self.notify_ui();
                    }
                }
            }

            let t0 = Instant::now();
            let adc = kb.read_adc_raw()?;
            let trip = kb.read_trip_raw()?;
            let sweep_ms = t0.elapsed().as_secs_f32() * 1000.0;

            if baseline.len() != total {
                baseline = adc.clone();
                observed_range = vec![ASSUMED_RANGE; total];
            }

            let mut keys = Vec::with_capacity(total);
            for i in 0..total {
                let delta = adc[i] as i32 - baseline[i] as i32;
                let mag = delta.abs();
                if mag > observed_range[i] {
                    observed_range[i] = mag;
                }
                let span = observed_range[i].max(ASSUMED_RANGE) as f32;
                let raw_trip = *trip.get(i).unwrap_or(&0);
                let (travel, mm, src) = if raw_trip > 0 {
                    let mm = raw_trip as f32 / 100.0;
                    let t = (raw_trip as f32 / FULL_TRAVEL_RAW).min(1.0);
                    (t, mm, "trip")
                } else if mag > NOISE_FLOOR {
                    let t = (mag as f32 / span).min(1.0);
                    let mm = ((t * FULL_TRAVEL_RAW / 100.0) * 100.0).round() / 100.0;
                    (t, mm, "sensor")
                } else {
                    (0.0, 0.0, "rest")
                };

                let (row, col) = kb.key_rowcol(i);
                keys.push(KeyTelemetry {
                    i,
                    row,
                    col,
                    name: names.get(i).cloned().unwrap_or_else(|| "?".into()),
                    adc: adc[i],
                    rest: baseline[i],
                    delta,
                    trip: raw_trip,
                    travel,
                    mm,
                    src,
                    cal: calibration.get(i).copied().unwrap_or(0) != 0,
                });
            }

            // A full sweep worked, so the next failure starts the backoff over.
            *backoff_secs = 1;
            count += 1;
            window_count += 1;
            let elapsed = window_start.elapsed().as_secs_f32();
            if elapsed >= 1.0 {
                hz = window_count as f32 / elapsed;
                window_start = Instant::now();
                window_count = 0;
                profiles = available_profiles(&self.profile_dir);
            }

            let cur_focus = self.snapshot.lock().unwrap().focus.clone();
            let active_prof = self.active_profile.lock().unwrap().clone();
            let calibrated = calibration.iter().filter(|&&v| v != 0).count();

            let travel_now: Vec<u16> = keys.iter().map(|k| shown_travel(k.mm)).collect();
            let meta_now = (hz.round() as u32, active_prof.clone());
            let changed = travel_now != shown || meta_now != shown_meta;
            shown = travel_now;
            shown_meta = meta_now;

            {
                let mut snap = self.snapshot.lock().unwrap();
                *snap = Snapshot {
                    keys,
                    calibrated,
                    total,
                    sample_hz: hz,
                    samples: count,
                    active_profile: active_prof,
                    profiles: profiles.clone(),
                    error: None,
                    sweep_ms,
                    connected: true,
                    focus: cur_focus,
                };
            }
            if changed {
                self.notify_ui();
            }

            let wait = match pace {
                Pace::Live if self.focus.lock().unwrap().is_some() => Duration::from_millis(5),
                Pace::Live => self.interval,
                _ => BACKGROUND_INTERVAL.max(self.interval),
            };
            self.wait_for_job(kb, wait);
        }
        Ok(())
    }
}
