use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

use crate::features::{DksAction, LightInfo, MacroStep};
use crate::profile::{Profile, TriggerRule};
use crate::sampler::{DiagnosticReportBundle, FullConfig, KeymapOverview, OnboardState, Snapshot};
use crate::switcher::RunningProcess;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Hud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudView {
    Equipment,
    Macros,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    ChangeKeySetting,
    LightingSetting,
    Performance,
    AdvancedKey,
    AppTrigger,
    OtherSettings,
}

#[allow(dead_code)]
impl Tab {
    pub const ALL: [Self; 6] = [
        Self::ChangeKeySetting,
        Self::LightingSetting,
        Self::Performance,
        Self::AdvancedKey,
        Self::AppTrigger,
        Self::OtherSettings,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfSubtab {
    Travel,
    Calibration,
    Performance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvSubtab {
    Dks,
    Mt,
    Rs,
    Socd,
}

impl AdvSubtab {
    pub const ALL: [Self; 4] = [Self::Dks, Self::Mt, Self::Rs, Self::Socd];

    pub fn title(self) -> &'static str {
        match self {
            Self::Dks => "Dynamic Key Stroke (DKS)",
            Self::Mt => "Mod-Tap (MT)",
            Self::Rs => "Rappy Snappy (RS)",
            Self::Socd => "SOCD (Snap Tap)",
        }
    }
}

#[derive(Debug, Clone)]
pub enum AdvEdit {
    Rs {
        index: u8,
        rs_apc_lv: u16,
        rt_sw: u8,
        k1: Option<(u8, u8, u16)>,
        k2: Option<(u8, u8, u16)>,
    },
    Socd {
        index: u8,
        mode: String,
        rs_apc_lv: u16,
        rt_sw: u8,
        k1: Option<(u8, u8, u16)>,
        k2: Option<(u8, u8, u16)>,
    },
    Mt {
        index: u8,
        tap: u16,
        hold: u16,
        timer_ms: u16,
    },
    Dks {
        index: u8,
        actions: [DksAction; 4],
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdvSlotPick {
    Key1,
    Key2,
    Tap,
    Hold,
    Dks(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GaugePhase {
    Idle,
    Down,
    Up,
}

#[derive(Debug, Clone)]
pub struct TravelGaugeState {
    phase: GaugePhase,
    pub deepest: f32,
    pub shallowest: f32,
}

impl Default for TravelGaugeState {
    fn default() -> Self {
        Self {
            phase: GaugePhase::Idle,
            deepest: 0.0,
            shallowest: 0.0,
        }
    }
}

impl TravelGaugeState {
    pub fn reset(&mut self) {
        self.phase = GaugePhase::Idle;
        self.deepest = 0.0;
        self.shallowest = 0.0;
    }

    pub fn is_pressed(&self) -> bool {
        self.phase == GaugePhase::Down
    }

    pub fn step(
        &mut self,
        mm: f32,
        act_mm: f32,
        rt_enabled: bool,
        press_mm: f32,
        release_mm: f32,
    ) -> bool {
        if !rt_enabled {
            self.phase = if mm >= act_mm {
                GaugePhase::Down
            } else {
                GaugePhase::Idle
            };
            return self.is_pressed();
        }
        match self.phase {
            GaugePhase::Idle => {
                if mm >= act_mm {
                    self.phase = GaugePhase::Down;
                    self.deepest = mm;
                }
            }
            GaugePhase::Down => {
                if mm > self.deepest {
                    self.deepest = mm;
                }
                if mm <= self.deepest - release_mm {
                    self.phase = GaugePhase::Up;
                    self.shallowest = mm;
                } else if mm < act_mm {
                    self.phase = GaugePhase::Idle;
                }
            }
            GaugePhase::Up => {
                if mm < self.shallowest {
                    self.shallowest = mm;
                }
                if mm < act_mm {
                    self.phase = GaugePhase::Idle;
                } else if mm >= self.shallowest + press_mm {
                    self.phase = GaugePhase::Down;
                    self.deepest = mm;
                }
            }
        }
        self.is_pressed()
    }
}

#[derive(Debug, Clone)]
pub struct LightingDraft {
    pub effect: u8,
    pub effect_num_str: String,
    pub speed: u8,
    pub brightness: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub hex_str: String,
    pub dirty: bool,
}

impl Default for LightingDraft {
    fn default() -> Self {
        Self {
            effect: 0,
            effect_num_str: "0".into(),
            speed: 128,
            brightness: 0,
            r: 255,
            g: 255,
            b: 255,
            hex_str: "#ffffff".into(),
            dirty: false,
        }
    }
}

impl LightingDraft {
    pub fn sync_from_profile(&mut self, prof: &Profile) {
        self.dirty = false;
        let has_light = prof.light.is_some();
        let li = prof.light.clone().unwrap_or_default();
        self.effect = li.effect;
        self.effect_num_str = li.effect.to_string();
        self.speed = if li.speed >= 1 { li.speed } else { 128 };
        self.brightness = li.brightness;
        if !has_light && li.r == 0 && li.g == 0 && li.b == 0 {
            self.r = 255;
            self.g = 255;
            self.b = 255;
        } else {
            self.r = li.r;
            self.g = li.g;
            self.b = li.b;
        }
        self.hex_str = format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b);
    }

    pub fn update_hex_from_rgb(&mut self) {
        self.hex_str = format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b);
    }
}

#[derive(Debug, Clone)]
pub struct PerfDraft {
    pub act_mm: f32,
    pub rt_enabled: bool,
    pub rt_press_mm: f32,
    pub rt_release_mm: f32,
    pub wasd_switch: bool,
    pub mac_switch: bool,
    pub win_lock: bool,
    pub nkro_switch: bool,
    pub bottom_optimize: bool,
    pub rgb_area: bool,
    pub game_mode: u8,
    pub last_sel_key: Option<usize>,
    pub dirty: bool,
    pub switches_dirty: bool,
}

impl Default for PerfDraft {
    fn default() -> Self {
        Self {
            act_mm: 1.50,
            rt_enabled: false,
            rt_press_mm: 0.50,
            rt_release_mm: 0.50,
            wasd_switch: false,
            mac_switch: false,
            win_lock: false,
            nkro_switch: false,
            bottom_optimize: false,
            rgb_area: false,
            game_mode: 0,
            last_sel_key: None,
            dirty: false,
            switches_dirty: false,
        }
    }
}

impl PerfDraft {
    pub fn sync_from_profile(&mut self, prof: &Profile, sel_key: Option<usize>, cols: usize) {
        self.dirty = false;
        self.switches_dirty = false;
        if let Some(i) = sel_key {
            let r = i / cols;
            let c = i % cols;
            self.act_mm = prof.actuation_for(r, c);
            let rt = prof.rapid_trigger_for(r, c);
            self.rt_enabled = rt.enabled;
            self.rt_press_mm = rt.press_mm;
            self.rt_release_mm = rt.release_mm;
        } else {
            self.act_mm = prof.actuation.default_mm;
            self.rt_enabled = prof.rapid_trigger.default.enabled;
            self.rt_press_mm = prof.rapid_trigger.default.press_mm;
            self.rt_release_mm = prof.rapid_trigger.default.release_mm;
        }
        let p = prof.performance.clone().unwrap_or_default();
        self.wasd_switch = p.wasd_switch.unwrap_or(0) != 0;
        self.mac_switch = p.mac_switch.unwrap_or(0) != 0;
        self.win_lock = p.win_lock.unwrap_or(0) != 0;
        self.nkro_switch = p.nkro_switch.unwrap_or(0) != 0;
        self.bottom_optimize = p.bottom_optimize.unwrap_or(0) != 0;
        self.rgb_area = p.rgb_area.unwrap_or(0) != 0;
        self.game_mode = p.game_mode.unwrap_or(0);
        self.last_sel_key = sel_key;
    }
}

#[derive(Debug, Clone)]
pub struct AppTriggerDraft {
    pub rows: Vec<TriggerRule>,
    pub running_procs: Vec<RunningProcess>,
    pub selected_proc_idx: usize,
    pub focused_row: usize,
}

impl Default for AppTriggerDraft {
    fn default() -> Self {
        Self {
            rows: vec![TriggerRule::default()],
            running_procs: Vec::new(),
            selected_proc_idx: 0,
            focused_row: 0,
        }
    }
}

impl AppTriggerDraft {
    pub fn sync_from_profile(&mut self, prof: &Profile) {
        let mut list = prof.trigger_list();
        if list.is_empty() {
            list.push(TriggerRule::default());
        }
        self.rows = list;
        self.focused_row = 0;
    }
}

#[derive(Debug, Clone)]
pub struct MacroDraft {
    pub selected_slot: usize,
    pub steps: Vec<MacroStep>,
    pub recording: bool,
    pub last_rec_at: Option<Instant>,
    pub rec_modifiers: egui::Modifiers,
    pub add_kind: String,
    pub add_key_text: String,
    pub add_delay_ms: u32,
    pub dirty: bool,
}

impl Default for MacroDraft {
    fn default() -> Self {
        Self {
            selected_slot: 0,
            steps: Vec::new(),
            recording: false,
            last_rec_at: None,
            rec_modifiers: egui::Modifiers::NONE,
            add_kind: "tap".into(),
            add_key_text: String::new(),
            add_delay_ms: 50,
            dirty: false,
        }
    }
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone)]
pub enum TextPromptPurpose {
    NewProfile,
    RenameProfile(String),
    DuplicateProfile(String),
}

#[derive(Debug, Clone)]
pub enum DeleteAdvKind {
    AdvancedKey(u8),
    TapDance(u8),
    Dks(u8),
}

#[derive(Debug, Clone)]
pub enum ConfirmPurpose {
    DeleteProfile(String),
    SaveOnboard(String),
    DeleteAdvBinding(DeleteAdvKind),
}

#[derive(Debug, Clone)]
pub enum TypedConfirmPurpose {
    CalibrateStart,
    UnlockBoard,
    FactoryReset,
}

pub enum ModalState {
    None,
    Settings {
        start_at_login: bool,
        hide_lighting: bool,
        close_to_tray: bool,
    },
    ColorCalibration {
        before_light: LightInfo,
        test_color: [u8; 3],
        gain: [f32; 3],
        note: String,
    },
    DeadZone {
        top_mm: f32,
        bottom_mm: f32,
    },
    DiagReport(DiagnosticReportBundle),
    AskText {
        title: String,
        label: String,
        value: String,
        ok_label: String,
        purpose: TextPromptPurpose,
    },
    AskConfirm {
        title: String,
        body: String,
        ok_label: String,
        danger: bool,
        purpose: ConfirmPurpose,
    },
    TypedConfirm {
        title: String,
        body: String,
        expected: String,
        input: String,
        ok_label: String,
        purpose: TypedConfirmPurpose,
    },
    RestorePreview {
        path: PathBuf,
        backup_json: serde_json::Value,
        summary_lines: Vec<String>,
        pending_count: usize,
    },
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ProfileSummary {
    pub name: String,
    pub has_keymap: bool,
}

#[derive(Debug, Clone)]
pub enum AsyncEvent {
    ConfigLoaded(Result<FullConfig, String>),
    KeymapOverview(Result<KeymapOverview, String>),
    DiagReportReady(Result<DiagnosticReportBundle, String>),
    BackupFinished(Result<PathBuf, String>),
    RestorePlanned(Result<(PathBuf, serde_json::Value, Vec<String>, usize), String>),
    RestoreApplied(Result<String, String>),
    ProcessesLoaded(Vec<RunningProcess>),
    ExePicked(String),
    ImportPicked(PathBuf),
    RestorePicked(PathBuf),
    Toast(String, bool),
    MacroSlotSaved(usize),
    RefreshProfilesAndConfig,
}

#[allow(dead_code)]
pub struct SharedViewRefs<'a> {
    pub config: Option<&'a FullConfig>,
    pub snapshot: &'a Snapshot,
    pub onboard: &'a OnboardState,
    pub edit_doc: Option<&'a Profile>,
    pub editing_name: Option<&'a str>,
    pub default_profile: &'a str,
    pub sel: &'a mut BTreeSet<usize>,
    pub layer: &'a mut usize,
    pub show_lighting: bool,
}
