pub mod advanced_key;
pub mod app_trigger;
pub mod keymap;
pub mod lighting;
pub mod macros;
pub mod other_settings;
pub mod performance;

use crate::features::{AdvancedKey, Dks, LightInfo, MacroStep, TapDance};
use crate::profile::{PerformanceSettings, TriggerRule};

#[derive(Debug, Clone)]
pub enum TabAction {
    Toast(String, bool),
    SetKeycode {
        layer: usize,
        row: usize,
        col: usize,
        keycode: u16,
    },
    ApplyProfileKeymap(String),
    CaptureProfileKeymap(String),
    RepairLegacyRgb,
    PatchLight(LightInfo),
    ApplyKeyColors {
        keys: Vec<usize>,
        rgb: [u8; 3],
        light: LightInfo,
    },
    SaveLightingFlash,
    OpenColorCalibration,
    ApplyActuationAndRt {
        keys: Vec<(usize, usize)>,
        act_mm: f32,
        rt_enabled: bool,
        rt_press_mm: f32,
        rt_release_mm: f32,
    },
    OpenDeadZoneModal,
    RequestCalibrationStart,
    CalibrationFinish,
    PatchPerformance(PerformanceSettings),
    SaveAdvancedKey(AdvancedKey),
    DeleteAdvancedKey(u8),
    SaveTapDance(TapDance),
    DeleteTapDance(u8),
    SaveDks(Dks),
    DeleteDks(u8),
    SetDefaultProfile {
        name: String,
        make_default: bool,
    },
    SaveTriggers(Vec<TriggerRule>),
    RefreshProcesses,
    BrowseExe,
    GenerateDiagReport {
        write_probe: bool,
    },
    ToggleBoardUnlock(bool),
    ExportProfile(String),
    TakeBackup,
    RestoreFromBackupFile,
    RequestFactoryReset,
    SaveMacroSlot {
        index: usize,
        steps: Vec<MacroStep>,
    },
    FocusKey(Option<(usize, usize)>),
}
