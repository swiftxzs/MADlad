use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::device::{Mad68, OpenOptions};
use crate::profile::{available_profiles, safe_profile_name, Profile};
use crate::sampler::Sampler;

pub const CONFIG_VERSION: u32 = 1;
const MAX_SWITCHER_LOG_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundApp {
    pub exe: String,
    pub path: String,
    pub title: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct RunningProcess {
    pub exe: String,
    pub path: String,
    pub title: String,
}

#[cfg(windows)]
mod win_fg {
    use super::{ForegroundApp, RunningProcess};
    use std::collections::HashMap;
    use std::path::Path;
    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, IsWindowVisible,
    };

    fn window_title(hwnd: HWND) -> String {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if got <= 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..got as usize])
        }
    }

    fn pid_image_path(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return String::new();
            }
            let mut stack_buf = [0u16; 512];
            let mut size = stack_buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, stack_buf.as_mut_ptr(), &mut size);
            if ok != 0 && size > 0 {
                CloseHandle(handle);
                return String::from_utf16_lossy(&stack_buf[..size as usize]);
            }
            let mut heap_buf = vec![0u16; 4096];
            let mut heap_size = heap_buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, heap_buf.as_mut_ptr(), &mut heap_size);
            CloseHandle(handle);
            if ok == 0 || heap_size == 0 {
                return String::new();
            }
            String::from_utf16_lossy(&heap_buf[..heap_size as usize])
        }
    }

    pub fn foreground_app() -> Option<ForegroundApp> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return None;
            }
            let title = window_title(hwnd);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return Some(ForegroundApp {
                    exe: String::new(),
                    path: String::new(),
                    title,
                });
            }
            let path = pid_image_path(pid);
            let exe = Path::new(&path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            Some(ForegroundApp { exe, path, title })
        }
    }

    struct EnumCtx {
        procs: HashMap<String, RunningProcess>,
        pid_cache: HashMap<u32, String>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let title = window_title(hwnd).trim().to_string();
        if title.is_empty() {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return 1;
        }
        let ctx = &mut *(lparam as *mut EnumCtx);
        let path = ctx
            .pid_cache
            .entry(pid)
            .or_insert_with(|| pid_image_path(pid))
            .clone();
        if path.is_empty() {
            return 1;
        }
        let Some(exe) = Path::new(&path).file_name().and_then(|s| s.to_str()) else {
            return 1;
        };
        if exe.is_empty() {
            return 1;
        }
        let exe = exe.to_string();
        ctx.procs
            .entry(exe.to_lowercase())
            .or_insert_with(|| RunningProcess { exe, path, title });
        1
    }

    pub fn list_windowed_processes() -> Vec<RunningProcess> {
        let mut ctx = EnumCtx {
            procs: HashMap::new(),
            pid_cache: HashMap::new(),
        };
        unsafe {
            EnumWindows(Some(enum_cb), (&mut ctx as *mut EnumCtx) as LPARAM);
        }
        let mut list: Vec<RunningProcess> = ctx.procs.into_values().collect();
        list.sort_by_cached_key(|a| a.exe.to_lowercase());
        list
    }
}

#[cfg(not(windows))]
mod win_fg {
    use super::{ForegroundApp, RunningProcess};
    pub fn foreground_app() -> Option<ForegroundApp> {
        None
    }
    pub fn list_windowed_processes() -> Vec<RunningProcess> {
        Vec::new()
    }
}

pub use win_fg::{foreground_app, list_windowed_processes};

fn glob_match_ci(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().flat_map(|c| c.to_lowercase()).collect();
    let t: Vec<char> = text.chars().flat_map(|c| c.to_lowercase()).collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut star_ti = 0usize;
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            star_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub profile: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_contains: Option<String>,
}

impl Rule {
    pub fn matches(&self, app: &ForegroundApp) -> bool {
        if let Some(ref exe) = self.exe {
            if !glob_match_ci(exe, &app.exe) {
                return false;
            }
        }
        if let Some(ref title) = self.title_contains {
            if !app.title.to_lowercase().contains(&title.to_lowercase()) {
                return false;
            }
        }
        self.exe.is_some() || self.title_contains.is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitcherConfig {
    #[serde(default = "default_cfg_version")]
    pub config_version: u32,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub default_profile: String,
    #[serde(default = "default_poll_ms")]
    pub poll_interval_ms: u64,
    #[serde(default = "default_debounce_ms")]
    pub debounce_ms: u64,
    #[serde(default = "default_min_dwell_ms")]
    pub min_dwell_ms: u64,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn default_cfg_version() -> u32 {
    CONFIG_VERSION
}
fn default_true() -> bool {
    true
}
fn default_poll_ms() -> u64 {
    400
}
fn default_debounce_ms() -> u64 {
    800
}
fn default_min_dwell_ms() -> u64 {
    3000
}

impl Default for SwitcherConfig {
    fn default() -> Self {
        Self {
            config_version: CONFIG_VERSION,
            enabled: true,
            default_profile: String::new(),
            poll_interval_ms: 400,
            debounce_ms: 800,
            min_dwell_ms: 3000,
            rules: Vec::new(),
        }
    }
}

impl SwitcherConfig {
    pub fn resolve(&self, app: Option<&ForegroundApp>) -> Option<String> {
        if let Some(a) = app {
            for rule in &self.rules {
                if rule.matches(a) {
                    return Some(rule.profile.clone());
                }
            }
        }
        if self.default_profile.is_empty() {
            None
        } else {
            Some(self.default_profile.clone())
        }
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let stripped = raw.trim_start_matches('\u{feff}');
        let mut cfg: Self = serde_json::from_str(stripped).map_err(|e| e.to_string())?;
        if cfg.config_version > CONFIG_VERSION {
            return Err(format!(
                "unsupported config_version {}, expected {} or older",
                cfg.config_version, CONFIG_VERSION
            ));
        }
        // Reject any path-traversal or invalid profile names loaded from disk.
        if !cfg.default_profile.is_empty() && safe_profile_name(&cfg.default_profile).is_err() {
            cfg.default_profile.clear();
        }
        cfg.rules.retain(|r| safe_profile_name(&r.profile).is_ok());
        Ok(cfg)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut copy = self.clone();
        copy.config_version = CONFIG_VERSION;
        let text = serde_json::to_string_pretty(&copy).map_err(|e| e.to_string())?;
        crate::paths::atomic_write(path, text.as_bytes())
    }
}

#[derive(Debug, Clone)]
pub struct SwitchEvent {
    pub ok: bool,
    pub app: Option<ForegroundApp>,
    pub profile: String,
    pub writes: usize,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitcherHealth {
    Active,
    Paused,
    Error,
}

#[derive(Debug, Clone)]
pub struct SwitcherStatus {
    pub enabled: bool,
    pub health: SwitcherHealth,
    pub active_profile: Option<String>,
    pub current_app: Option<ForegroundApp>,
    pub last_note: String,
}

pub struct SwitcherState {
    pub config: SwitcherConfig,
    pub active_profile: Option<String>,
    pub last_applied: Option<String>,
    pub current_app: Option<ForegroundApp>,
    pub last_note: String,
    pub health: SwitcherHealth,
    last_switch_at: Option<Instant>,
    candidate: Option<String>,
    candidate_since: Instant,
    retry_after: Option<Instant>,
    consecutive_failures: usize,
    // Reconnect / sleep-wake detection state (see watch_connection).
    was_connected: Option<bool>,
    last_connect_gen: u64,
    conn_checked: bool,
    checked_at: Instant,
    restore_at: Option<Instant>,
    restore_tries: usize,
}

const BACKOFF_SECONDS: &[u64] = &[2, 5, 15, 60];
const CONN_CHECK_EVERY: Duration = Duration::from_secs(1);
const SLEEP_GAP: Duration = Duration::from_secs(15);
const RECONNECT_SETTLE: Duration = Duration::from_secs(1);
const RECONNECT_RESTORE_TRIES: usize = 5;

type RestoreOp = Box<dyn FnOnce(&mut Mad68) -> Result<usize, String> + Send>;

pub struct Switcher {
    profile_dir: PathBuf,
    config_path: PathBuf,
    log_path: PathBuf,
    dry_run: bool,
    sampler: Option<Arc<Sampler>>,
    stop: Arc<AtomicBool>,
    config_io_lock: Mutex<()>,
    inner: Arc<Mutex<SwitcherState>>,
}

impl Switcher {
    pub fn new(
        profile_dir: PathBuf,
        config_path: PathBuf,
        log_path: PathBuf,
        dry_run: bool,
    ) -> Self {
        let config = if config_path.exists() {
            SwitcherConfig::load(&config_path).unwrap_or_default()
        } else {
            let c = SwitcherConfig::default();
            let _ = c.save(&config_path);
            c
        };
        let health = if config.enabled {
            SwitcherHealth::Active
        } else {
            SwitcherHealth::Paused
        };
        let now = Instant::now();
        Self {
            profile_dir,
            config_path,
            log_path,
            dry_run,
            sampler: None,
            stop: Arc::new(AtomicBool::new(false)),
            config_io_lock: Mutex::new(()),
            inner: Arc::new(Mutex::new(SwitcherState {
                config,
                active_profile: None,
                last_applied: None,
                current_app: None,
                last_note: String::new(),
                health,
                last_switch_at: None,
                candidate: None,
                candidate_since: now,
                retry_after: None,
                consecutive_failures: 0,
                was_connected: None,
                last_connect_gen: 0,
                conn_checked: false,
                checked_at: now,
                restore_at: None,
                restore_tries: 0,
            })),
        }
    }

    pub fn with_sampler(mut self, sampler: Arc<Sampler>) -> Self {
        self.sampler = Some(sampler);
        self
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    pub fn status(&self) -> SwitcherStatus {
        let s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        SwitcherStatus {
            enabled: s.config.enabled,
            health: s.health.clone(),
            active_profile: s.active_profile.clone(),
            current_app: s.current_app.clone(),
            last_note: s.last_note.clone(),
        }
    }

    #[allow(dead_code)]
    pub fn available_profiles(&self) -> Vec<String> {
        available_profiles(&self.profile_dir)
    }

    pub fn set_enabled(&self, enabled: bool) {
        let _io = self
            .config_io_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            s.config.enabled = enabled;
            s.health = if enabled {
                SwitcherHealth::Active
            } else {
                SwitcherHealth::Paused
            };
            s.last_note = if enabled {
                String::new()
            } else {
                "auto-switch paused".to_string()
            };
        }
        self.save_enabled_to_disk(enabled);
    }

    fn save_enabled_to_disk(&self, enabled: bool) {
        let mut on_disk = if self.config_path.exists() {
            match SwitcherConfig::load(&self.config_path) {
                Ok(c) => c,
                Err(_) => return,
            }
        } else {
            SwitcherConfig::default()
        };
        on_disk.enabled = enabled;
        if on_disk.save(&self.config_path).is_ok() {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            s.config.rules = on_disk.rules;
            s.config.default_profile = on_disk.default_profile;
        }
    }

    pub fn reload_config(&self) {
        let _io = self
            .config_io_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Ok(fresh) = SwitcherConfig::load(&self.config_path) {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let enabled = fresh.enabled;
            s.config = fresh;
            s.health = if enabled {
                SwitcherHealth::Active
            } else {
                SwitcherHealth::Paused
            };
            s.last_note = "config reloaded".to_string();
        }
    }

    pub fn reload_rules_preserve_enabled(&self) {
        let _io = self
            .config_io_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Ok(fresh) = SwitcherConfig::load(&self.config_path) {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            s.config.rules = fresh.rules;
            s.config.default_profile = fresh.default_profile;
            s.config.poll_interval_ms = fresh.poll_interval_ms;
            s.config.debounce_ms = fresh.debounce_ms;
            s.config.min_dwell_ms = fresh.min_dwell_ms;
        }
    }

    pub fn set_active_profile_hint(&self, name: Option<String>) {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        s.active_profile = name.clone();
        s.last_applied = name;
        s.last_switch_at = Some(Instant::now());
    }

    fn log_event(&self, ev: &SwitchEvent) {
        if ev.writes > 0 || !ev.note.is_empty() {
            if let Ok(meta) = std::fs::metadata(&self.log_path) {
                if meta.len() >= MAX_SWITCHER_LOG_BYTES {
                    let prev = self.log_path.with_extension("log.old");
                    let _ = std::fs::rename(&self.log_path, &prev);
                }
            }
            let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
            let exe = ev
                .app
                .as_ref()
                .map(|a| a.exe.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("-");
            let line = format!(
                "{ts}  app={exe:<24} profile={:<12} writes={:<4} {}",
                ev.profile, ev.writes, ev.note
            );
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.log_path)
            {
                use std::io::Write;
                let _ = writeln!(file, "{line}");
            }
        }
    }

    fn note_failure(s: &mut SwitcherState, now: Instant) -> u64 {
        let idx = s.consecutive_failures.min(BACKOFF_SECONDS.len() - 1);
        let secs = BACKOFF_SECONDS[idx];
        s.retry_after = Some(now + Duration::from_secs(secs));
        s.consecutive_failures += 1;
        s.health = SwitcherHealth::Error;
        secs
    }

    fn note_success(s: &mut SwitcherState, now: Instant, name: &str) {
        s.active_profile = Some(name.to_string());
        s.last_applied = Some(name.to_string());
        s.last_switch_at = Some(now);
        s.retry_after = None;
        s.consecutive_failures = 0;
        s.health = if s.config.enabled {
            SwitcherHealth::Active
        } else {
            SwitcherHealth::Paused
        };
    }

    pub fn apply_profile(&self, name: &str, force: bool) -> SwitchEvent {
        let now = Instant::now();
        let current_app = {
            let s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if !force && s.active_profile.as_deref() == Some(name) {
                return SwitchEvent {
                    ok: true,
                    app: s.current_app.clone(),
                    profile: name.to_string(),
                    writes: 0,
                    note: "already active".into(),
                };
            }
            s.current_app.clone()
        };

        let safe_name = match safe_profile_name(name) {
            Ok(n) => n,
            Err(err) => {
                let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Self::note_failure(&mut s, now);
                let note = format!("invalid profile name '{name}': {err}");
                s.last_note = note.clone();
                let ev = SwitchEvent {
                    ok: false,
                    app: current_app,
                    profile: name.to_string(),
                    writes: 0,
                    note,
                };
                self.log_event(&ev);
                return ev;
            }
        };

        let path = self.profile_dir.join(format!("{safe_name}.json"));
        let prof = match Profile::load(&path) {
            Ok(p) => p,
            Err(err) => {
                let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                Self::note_failure(&mut s, now);
                let note = if !path.exists() {
                    format!("profile '{safe_name}' not found")
                } else {
                    format!("profile '{safe_name}' unreadable: {err}")
                };
                s.last_note = note.clone();
                let ev = SwitchEvent {
                    ok: false,
                    app: current_app,
                    profile: safe_name,
                    writes: 0,
                    note,
                };
                self.log_event(&ev);
                return ev;
            }
        };

        let dry_run = self.dry_run;
        let run_on_kb = move |kb: &mut Mad68| -> Result<(usize, String), String> {
            let plan = prof.plan(kb, false)?;
            if plan.is_empty() {
                return Ok((0, "device already matched".into()));
            }
            if dry_run {
                return Ok((
                    0,
                    format!("dry run: would send {} packet(s)", plan.packet_estimate()),
                ));
            }
            let packets = plan.execute(kb, false)?;
            Ok((packets, String::new()))
        };

        // Route through the single-owner Sampler when attached so we never open
        // a second concurrent HID handle against the same interface.
        let res = if let Some(ref sampler) = self.sampler {
            sampler.clear_preview();
            sampler.submit(run_on_kb)
        } else {
            let opts = OpenOptions {
                writes: !dry_run,
                ..Default::default()
            };
            Mad68::open(opts).and_then(|mut kb| run_on_kb(&mut kb))
        };

        let ev = {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            match res {
                Ok((writes, note)) => {
                    Self::note_success(&mut s, now, &safe_name);
                    s.last_note = note.clone();
                    SwitchEvent {
                        ok: true,
                        app: current_app,
                        profile: safe_name,
                        writes,
                        note,
                    }
                }
                Err(err) => {
                    let retry_in = Self::note_failure(&mut s, now);
                    let note = format!("apply failed: {err} (retry in {retry_in}s)");
                    s.last_note = note.clone();
                    SwitchEvent {
                        ok: false,
                        app: current_app,
                        profile: safe_name,
                        writes: 0,
                        note,
                    }
                }
            }
        };
        if ev.ok {
            if let Some(ref sampler) = self.sampler {
                sampler.set_active_profile(Some(ev.profile.clone()));
            }
        }
        self.log_event(&ev);
        ev
    }

    /// Re-sends the last applied profile's volatile RAM settings (actuation,
    /// rapid trigger, lighting) after a USB replug or PC sleep/wake. Never writes
    /// to keyboard flash.
    pub fn restore_after_reconnect(&self) -> Option<SwitchEvent> {
        self.restore_after_reconnect_with(|run_on_kb| {
            if let Some(ref sampler) = self.sampler {
                sampler.clear_preview();
                sampler.submit(run_on_kb)
            } else {
                let opts = OpenOptions {
                    writes: true,
                    ..Default::default()
                };
                Mad68::open(opts).and_then(|mut kb| run_on_kb(&mut kb))
            }
        })
    }

    fn restore_after_reconnect_with<E>(&self, exec: E) -> Option<SwitchEvent>
    where
        E: FnOnce(RestoreOp) -> Result<usize, String>,
    {
        let (name, current_app) = {
            let s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (s.last_applied.clone()?, s.current_app.clone())
        };
        if self.dry_run {
            return None;
        }
        let safe_name = safe_profile_name(&name).ok()?;
        let path = self.profile_dir.join(format!("{safe_name}.json"));
        let prof = Profile::load(&path).ok()?;

        let run_on_kb: RestoreOp = Box::new(move |kb: &mut Mad68| -> Result<usize, String> {
            let plan = prof.plan(kb, false)?.temporary_only();
            if plan.is_empty() {
                Ok(0)
            } else {
                plan.execute(kb, false)
            }
        });

        let res = exec(run_on_kb);

        let ev = {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            match res {
                Ok(writes) => {
                    let note = if writes > 0 {
                        "restored after reconnect"
                    } else {
                        "verified after reconnect"
                    };
                    s.active_profile = Some(safe_name.clone());
                    s.last_note = note.to_string();
                    SwitchEvent {
                        ok: true,
                        app: current_app,
                        profile: safe_name,
                        writes,
                        note: note.into(),
                    }
                }
                Err(err) => {
                    let note = format!("restore failed: {err}");
                    s.last_note = note.clone();
                    SwitchEvent {
                        ok: false,
                        app: current_app,
                        profile: safe_name,
                        writes: 0,
                        note,
                    }
                }
            }
        };
        if ev.ok {
            if let Some(ref sampler) = self.sampler {
                sampler.set_active_profile(Some(ev.profile.clone()));
            }
        }
        self.log_event(&ev);
        Some(ev)
    }

    fn update_connection_state(
        s: &mut SwitcherState,
        now: Instant,
        present: bool,
        connect_gen: u64,
    ) -> bool {
        let gap = now.saturating_duration_since(s.checked_at);
        let slept = s.conn_checked && gap > SLEEP_GAP;
        s.checked_at = now;
        s.conn_checked = true;

        let was = s.was_connected.replace(present);
        let prev_gen = s.last_connect_gen;
        if connect_gen != 0 {
            s.last_connect_gen = connect_gen;
        }
        if !present {
            s.restore_at = None;
            return false;
        }
        let reconnected =
            was == Some(false) || (prev_gen != 0 && connect_gen != 0 && connect_gen != prev_gen);
        if reconnected || slept {
            s.retry_after = None;
            s.consecutive_failures = 0;
            s.restore_at = Some(now + RECONNECT_SETTLE);
            s.restore_tries = 0;
            return false;
        }
        s.restore_at.is_some_and(|at| now >= at)
    }

    /// Watches for USB disconnect -> reconnect or a monotonic gap > 15s (PC sleep/wake)
    /// once per second and re-applies `last_applied` using volatile writes only.
    /// Runs even when automatic app-switching is disabled.
    pub fn watch_connection(&self) -> Option<SwitchEvent> {
        let now = Instant::now();
        let should_check = {
            let s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            !s.conn_checked || now.saturating_duration_since(s.checked_at) >= CONN_CHECK_EVERY
        };
        if !should_check {
            return None;
        }

        // Check presence via the single-owner Sampler when attached so we never
        // open a competing HID handle.
        let (present, connect_gen) = if let Some(ref sampler) = self.sampler {
            (sampler.is_connected(), sampler.connect_generation())
        } else {
            (crate::device::find_config_interface(None).is_ok(), 0)
        };

        let ready_to_restore = {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            Self::update_connection_state(&mut s, now, present, connect_gen)
        };

        if !ready_to_restore {
            return None;
        }

        let ev = self.restore_after_reconnect();
        {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            s.restore_tries += 1;
            let failed = ev.as_ref().is_some_and(|e| !e.ok);
            if !failed || s.restore_tries >= RECONNECT_RESTORE_TRIES {
                s.restore_at = None;
            } else {
                s.restore_at = Some(Instant::now() + Duration::from_secs(BACKOFF_SECONDS[0]));
            }
        }
        ev
    }

    pub fn poll_once(&self) -> Option<SwitchEvent> {
        // Always monitor disconnect/reconnect & sleep/wake, even when auto-switch is paused.
        if let Some(ev) = self.watch_connection() {
            return Some(ev);
        }
        if self
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .restore_at
            .is_some()
        {
            return None;
        }
        let app = foreground_app();
        let want = {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            s.current_app = app.clone();
            if !s.config.enabled {
                return None;
            }
            let Some(want) = s.config.resolve(app.as_ref()) else {
                s.candidate = None;
                return None;
            };
            let now = Instant::now();
            if s.candidate.as_deref() != Some(&want) {
                s.candidate = Some(want);
                s.candidate_since = now;
                s.retry_after = None;
                s.consecutive_failures = 0;
                return None;
            }
            if s.active_profile.as_deref() == Some(&want) {
                return None;
            }
            if s.retry_after.is_some_and(|t| now < t) {
                return None;
            }
            if now.duration_since(s.candidate_since).as_millis() < s.config.debounce_ms as u128 {
                return None;
            }
            if let Some(last) = s.last_switch_at {
                if now.duration_since(last).as_millis() < s.config.min_dwell_ms as u128 {
                    return None;
                }
            }
            want
        };
        Some(self.apply_profile(&want, false))
    }

    #[cfg(test)]
    pub(crate) fn step_connection_for_test(
        &self,
        now: Instant,
        present: bool,
        connect_gen: u64,
    ) -> bool {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::update_connection_state(&mut s, now, present, connect_gen)
    }

    #[cfg(test)]
    pub(crate) fn set_backoff_for_test(&self, retry_after: Option<Instant>, failures: usize) {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        s.retry_after = retry_after;
        s.consecutive_failures = failures;
    }

    #[cfg(test)]
    pub(crate) fn state_for_test(&self) -> (Option<Instant>, Option<Instant>, usize) {
        let s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        (s.restore_at, s.retry_after, s.consecutive_failures)
    }

    #[cfg(test)]
    pub(crate) fn restore_after_reconnect_on_kb_for_test(
        &self,
        kb: &mut Mad68,
    ) -> Option<SwitchEvent> {
        self.restore_after_reconnect_with(|f| f(kb))
    }

    pub fn poll_interval_ms(&self) -> u64 {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .config
            .poll_interval_ms
            .max(100)
    }

    pub fn startup_apply(&self) {
        let app = foreground_app();
        let want = {
            let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            s.current_app = app.clone();
            if !s.config.enabled {
                None
            } else {
                s.config.resolve(app.as_ref())
            }
        };
        if let Some(name) = want {
            self.apply_profile(&name, false);
        }
    }
}

pub fn reconcile_rules(profile_dir: &Path, config_path: &Path) -> usize {
    let mut cfg = if config_path.exists() {
        match SwitcherConfig::load(config_path) {
            Ok(c) => c,
            Err(_) => return 0,
        }
    } else {
        SwitcherConfig::default()
    };

    let mut wanted = Vec::new();
    for name in available_profiles(profile_dir) {
        let p = profile_dir.join(format!("{name}.json"));
        if let Ok(prof) = Profile::load(&p) {
            for t in prof.trigger_list() {
                wanted.push(Rule {
                    profile: name.clone(),
                    exe: if t.exe.is_empty() { None } else { Some(t.exe) },
                    title_contains: if t.title.is_empty() {
                        None
                    } else {
                        Some(t.title)
                    },
                });
            }
        }
    }

    if cfg.rules == wanted {
        return 0;
    }
    cfg.rules = wanted;
    let count = cfg.rules.len();
    let _ = cfg.save(config_path);
    count
}

pub fn sync_rule_for(_profile_dir: &Path, config_path: &Path, name: &str, prof: &Profile) {
    let mut cfg = if config_path.exists() {
        match SwitcherConfig::load(config_path) {
            Ok(c) => c,
            Err(_) => return,
        }
    } else {
        SwitcherConfig::default()
    };

    let triggers = prof.trigger_list();
    let exes: std::collections::HashSet<String> = triggers
        .iter()
        .filter(|t| !t.exe.is_empty() && t.title.is_empty())
        .map(|t| t.exe.to_lowercase())
        .collect();

    cfg.rules.retain(|r| {
        if r.profile == name {
            return false;
        }
        if let Some(ref exe) = r.exe {
            if r.title_contains.is_none() && exes.contains(&exe.to_lowercase()) {
                return false;
            }
        }
        true
    });

    for t in triggers {
        cfg.rules.push(Rule {
            profile: name.to_string(),
            exe: if t.exe.is_empty() { None } else { Some(t.exe) },
            title_contains: if t.title.is_empty() {
                None
            } else {
                Some(t.title)
            },
        });
    }
    let _ = cfg.save(config_path);
}

pub fn switcher_references(config_path: &Path, name: &str) -> Vec<String> {
    let Ok(cfg) = SwitcherConfig::load(config_path) else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    if cfg.default_profile == name {
        hits.push("default_profile".to_string());
    }
    for r in cfg.rules {
        if r.profile == name {
            hits.push(
                r.exe
                    .or(r.title_contains)
                    .unwrap_or_else(|| "rule".to_string()),
            );
        }
    }
    hits
}
