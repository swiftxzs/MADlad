#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{OnceLock, RwLock};

pub const VENDOR_ID: u16 = 0x373B;
pub const PRODUCT_ID: u16 = 0x1058;
pub const BOOTLOADER_PRODUCT_ID: u16 = 0x2024;
pub const KNOWN_PROTOCOL_VERSION: u16 = 9;

pub const USAGE_PAGE: u16 = 0xFF60;
pub const USAGE: u16 = 0x61;

pub const REPORT_SIZE: usize = 0x20; // 32 bytes
pub const PAYLOAD_OFFSET: usize = 0x01;
pub const MAX_PAYLOAD: usize = REPORT_SIZE - PAYLOAD_OFFSET; // 31
pub const BUFFER_HEADER: usize = 3;
pub const MAX_BUFFER_CHUNK: usize = MAX_PAYLOAD - BUFFER_HEADER; // 28

pub const CUSTOM_CHANNEL: u8 = 0x96;
pub const DATA_REPORTING_PREFIX: [u8; 3] = [0x02, CUSTOM_CHANNEL, 0x14];

pub const BULK_OFFSET_AT: usize = 5;
pub const BULK_SIZE_AT: usize = 7;
pub const BULK_READ_DATA_AT: usize = 8;
pub const BULK_FLASH_OP_AT: usize = 8;
pub const BULK_WRITE_DATA_AT: usize = 9;

pub const ACTUATION_ENTRY_V2: usize = 2;
pub const RAPID_TRIGGER_ENTRY_V2: usize = 5;

pub const MAX_ACTUATION_READ: usize = (REPORT_SIZE - BULK_READ_DATA_AT) / ACTUATION_ENTRY_V2;
pub const MAX_ACTUATION_WRITE: usize = (REPORT_SIZE - BULK_WRITE_DATA_AT) / ACTUATION_ENTRY_V2;
pub const MAX_RT_READ: usize = (REPORT_SIZE - BULK_READ_DATA_AT) / RAPID_TRIGGER_ENTRY_V2;
pub const MAX_RT_WRITE: usize = (REPORT_SIZE - BULK_WRITE_DATA_AT) / RAPID_TRIGGER_ENTRY_V2;

pub const LAYER_COUNT: usize = 4;
pub const MATRIX_ROWS: usize = 5;
pub const MATRIX_COLS: usize = 15;
pub const KEYCODE_SIZE: usize = 2;
pub const KEYMAP_SIZE: usize = LAYER_COUNT * MATRIX_ROWS * MATRIX_COLS * KEYCODE_SIZE;
pub const TOTAL_KEYS: usize = MATRIX_ROWS * MATRIX_COLS;

pub const BRIGHTNESS_MAX: u8 = 210;
pub const DEFAULT_EFFECT_SPEED: u8 = 128;
pub const DEFAULT_EFFECT_COLOUR: (u8, u8, u8) = (255, 255, 255);
pub const ANIMATED_EFFECTS: &[u8] = &[6, 7, 8, 9, 11, 13, 19, 23, 26, 28, 31, 36, 39];
pub const COLOUR_EFFECTS: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 26, 28, 31, 36];

pub const TRAVEL_UNIT_MM: f32 = 0.01;
pub const TRAVEL_MAX_RAW: u16 = 0xFFFF;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    GetProtocolVersion = 0x01,
    GetKeyboardValue = 0x02,
    SetKeyboardValue = 0x03,
    DynamicKeymapGetKeycode = 0x04,
    DynamicKeymapSetKeycode = 0x05,
    DynamicKeymapReset = 0x06,
    CustomSetValue = 0x07,
    CustomGetValue = 0x08,
    CustomSave = 0x09,
    EepromReset = 0x0A,
    BootloaderJump = 0x0B,
    DynamicKeymapMacroGetCount = 0x0C,
    DynamicKeymapMacroGetBufferSize = 0x0D,
    DynamicKeymapMacroGetBuffer = 0x0E,
    DynamicKeymapMacroSetBuffer = 0x0F,
    DynamicKeymapMacroReset = 0x10,
    DynamicKeymapGetLayerCount = 0x11,
    DynamicKeymapGetBuffer = 0x12,
    DynamicKeymapSetBuffer = 0x13,
    VialPrefix = 0xFE,
    Unhandled = 0xFF,
}

impl Cmd {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::GetProtocolVersion),
            0x02 => Some(Self::GetKeyboardValue),
            0x03 => Some(Self::SetKeyboardValue),
            0x04 => Some(Self::DynamicKeymapGetKeycode),
            0x05 => Some(Self::DynamicKeymapSetKeycode),
            0x06 => Some(Self::DynamicKeymapReset),
            0x07 => Some(Self::CustomSetValue),
            0x08 => Some(Self::CustomGetValue),
            0x09 => Some(Self::CustomSave),
            0x0A => Some(Self::EepromReset),
            0x0B => Some(Self::BootloaderJump),
            0x0C => Some(Self::DynamicKeymapMacroGetCount),
            0x0D => Some(Self::DynamicKeymapMacroGetBufferSize),
            0x0E => Some(Self::DynamicKeymapMacroGetBuffer),
            0x0F => Some(Self::DynamicKeymapMacroSetBuffer),
            0x10 => Some(Self::DynamicKeymapMacroReset),
            0x11 => Some(Self::DynamicKeymapGetLayerCount),
            0x12 => Some(Self::DynamicKeymapGetBuffer),
            0x13 => Some(Self::DynamicKeymapSetBuffer),
            0xFE => Some(Self::VialPrefix),
            0xFF => Some(Self::Unhandled),
            _ => None,
        }
    }

    pub fn is_write(self) -> bool {
        matches!(
            self,
            Self::SetKeyboardValue
                | Self::DynamicKeymapSetKeycode
                | Self::DynamicKeymapSetBuffer
                | Self::DynamicKeymapMacroSetBuffer
                | Self::CustomSetValue
                | Self::CustomSave
                | Self::DynamicKeymapReset
                | Self::DynamicKeymapMacroReset
                | Self::EepromReset
                | Self::BootloaderJump
        )
    }

    pub fn is_dangerous(self) -> bool {
        matches!(
            self,
            Self::DynamicKeymapReset
                | Self::DynamicKeymapMacroReset
                | Self::EepromReset
                | Self::BootloaderJump
        )
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vendor {
    TapDanceGet = 0x01,
    TapDanceSet = 0x02,
    OneTogTh = 0x03,
    OneRt = 0x07,
    Calibrate = 0x08,
    RealtimeAdcAxle = 0x09,
    RealtimeTripAxle = 0x0A,
    DeadBand = 0x0B,
    BufferTogTh = 0x0D, // also ENTRY_OP
    BufferRt = 0x0E,
    Dks = 0x0F,
    MixAxle = 0x10,
    Feature = 0x11,
    SaveLamplight = 0x12,
    Layer = 0x13,
    DataReporting = 0x14,
    ResetAll = 0x15,
    RealtimeAdcAxleBuffer = 0x16,
    RealtimeTripAxleBuffer = 0x17,
    CalibrationStart = 0x18,
    CalibrationFinish = 0x19,
    CompleteStatusBuffer = 0x1B,
    AdcTripCompStatusBuffer = 0x1C,
    BottomOptimizeSwitch = 0x1D,
    GameMode = 0x1E,
    Calibration = 0x1F,
    Rs = 0x20,
    BoxLight = 0x21,
    LightInfo = 0x41,
    SetCustomLamplight = 0x42,
    GetCustomLamplight = 0x45,
    Iap = 0x98,
}

impl Vendor {
    pub const ENTRY_OP: u8 = 0x0D;

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::TapDanceGet),
            0x02 => Some(Self::TapDanceSet),
            0x03 => Some(Self::OneTogTh),
            0x07 => Some(Self::OneRt),
            0x08 => Some(Self::Calibrate),
            0x09 => Some(Self::RealtimeAdcAxle),
            0x0A => Some(Self::RealtimeTripAxle),
            0x0B => Some(Self::DeadBand),
            0x0D => Some(Self::BufferTogTh),
            0x0E => Some(Self::BufferRt),
            0x0F => Some(Self::Dks),
            0x10 => Some(Self::MixAxle),
            0x11 => Some(Self::Feature),
            0x12 => Some(Self::SaveLamplight),
            0x13 => Some(Self::Layer),
            0x14 => Some(Self::DataReporting),
            0x15 => Some(Self::ResetAll),
            0x16 => Some(Self::RealtimeAdcAxleBuffer),
            0x17 => Some(Self::RealtimeTripAxleBuffer),
            0x18 => Some(Self::CalibrationStart),
            0x19 => Some(Self::CalibrationFinish),
            0x1B => Some(Self::CompleteStatusBuffer),
            0x1C => Some(Self::AdcTripCompStatusBuffer),
            0x1D => Some(Self::BottomOptimizeSwitch),
            0x1E => Some(Self::GameMode),
            0x1F => Some(Self::Calibration),
            0x20 => Some(Self::Rs),
            0x21 => Some(Self::BoxLight),
            0x41 => Some(Self::LightInfo),
            0x42 => Some(Self::SetCustomLamplight),
            0x45 => Some(Self::GetCustomLamplight),
            0x98 => Some(Self::Iap),
            _ => None,
        }
    }

    pub fn is_dangerous(self) -> bool {
        matches!(
            self,
            Self::Calibrate
                | Self::CalibrationStart
                | Self::CalibrationFinish
                | Self::ResetAll
                | Self::Iap
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::TapDanceGet => "TAP_DANCE_GET",
            Self::TapDanceSet => "TAP_DANCE_SET",
            Self::OneTogTh => "ONE_TOG_TH",
            Self::OneRt => "ONE_RT",
            Self::Calibrate => "CALIBRATE",
            Self::RealtimeAdcAxle => "REALTIME_ADC_AXLE",
            Self::RealtimeTripAxle => "REALTIME_TRIP_AXLE",
            Self::DeadBand => "DEAD_BAND",
            Self::BufferTogTh => "BUFFER_TOG_TH",
            Self::BufferRt => "BUFFER_RT",
            Self::Dks => "DKS",
            Self::MixAxle => "MIX_AXLE",
            Self::Feature => "FEATURE",
            Self::SaveLamplight => "SAVE_LAMPLIGHT",
            Self::Layer => "LAYER",
            Self::DataReporting => "DATA_REPORTING",
            Self::ResetAll => "RESET_ALL",
            Self::RealtimeAdcAxleBuffer => "REALTIME_ADC_AXLE_BUFFER",
            Self::RealtimeTripAxleBuffer => "REALTIME_TRIP_AXLE_BUFFER",
            Self::CalibrationStart => "CALIBRATION_START",
            Self::CalibrationFinish => "CALIBRATION_FINISH",
            Self::CompleteStatusBuffer => "COMPLETE_STATUS_BUFFER",
            Self::AdcTripCompStatusBuffer => "ADC_TRIP_COMP_STATUS_BUFFER",
            Self::BottomOptimizeSwitch => "BOTTOM_OPTIMIZE_SWITCH",
            Self::GameMode => "GAME_MODE",
            Self::Calibration => "CALIBRATION",
            Self::Rs => "RS",
            Self::BoxLight => "BOX_LIGHT",
            Self::LightInfo => "LIGHT_INFO",
            Self::SetCustomLamplight => "SET_CUSTOM_LAMPLIGHT",
            Self::GetCustomLamplight => "GET_CUSTOM_LAMPLIGHT",
            Self::Iap => "IAP",
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubField {
    Get = 0x01,
    GetBuffer = 0x02,
    Set = 0x03,
    SetBuffer = 0x04,
}

/// Flash operation byte in bulk actuation/RT write packets (`BULK_FLASH_OP_AT`).
///
/// Vendor flash-save sequence when persisting a whole table (`offset == 0`, `len == total_keys`):
/// - Volatile RAM write (no flash wear): `Normal` on every chunk.
/// - Single-chunk flash save: `EraseAndWrite` on the sole chunk.
/// - Multi-chunk flash save (`N >= 2`): `Erase` on chunk 0, `Normal` on middle chunks,
///   `Write` on the final chunk, with a settle pause (`FLASH_SETTLE`) after chunk 0 and
///   after the final chunk.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashOp {
    /// Volatile RAM write, or middle packet of a multi-packet flash commit.
    Normal = 0x00,
    /// Erase flash sector — first packet of a multi-packet flash commit.
    Erase = 0x01,
    /// Commit buffered writes to flash — final packet of a multi-packet flash commit.
    Write = 0x02,
    /// Erase and commit in a single packet (when the whole table fits in one chunk).
    EraseAndWrite = 0x03,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardValue {
    Uptime = 0x01,
    LayoutOptions = 0x02,
    SwitchMatrixState = 0x03,
    FirmwareVersion = 0x04,
    DeviceIndication = 0x05,
}

impl KeyboardValue {
    pub const ALL: [Self; 5] = [
        Self::Uptime,
        Self::LayoutOptions,
        Self::SwitchMatrixState,
        Self::FirmwareVersion,
        Self::DeviceIndication,
    ];

    pub fn is_volatile(self) -> bool {
        matches!(self, Self::Uptime | Self::SwitchMatrixState)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Uptime => "UPTIME",
            Self::LayoutOptions => "LAYOUT_OPTIONS",
            Self::SwitchMatrixState => "SWITCH_MATRIX_STATE",
            Self::FirmwareVersion => "FIRMWARE_VERSION",
            Self::DeviceIndication => "DEVICE_INDICATION",
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdvancedKeyMode {
    #[serde(rename = "NONE")]
    None = 0x00,
    #[serde(rename = "RS")]
    Rs = 0x01,
    #[serde(rename = "SOCD")]
    Socd = 0x02,
    #[serde(rename = "SOCD_KEY1")]
    SocdKey1 = 0x03,
    #[serde(rename = "SOCD_KEY2")]
    SocdKey2 = 0x04,
    #[serde(rename = "SOCD_BALANCE")]
    SocdBalance = 0x05,
    #[serde(rename = "OKS")]
    Oks = 0x06,
}

impl AdvancedKeyMode {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x00 => Some(Self::None),
            0x01 => Some(Self::Rs),
            0x02 => Some(Self::Socd),
            0x03 => Some(Self::SocdKey1),
            0x04 => Some(Self::SocdKey2),
            0x05 => Some(Self::SocdBalance),
            0x06 => Some(Self::Oks),
            _ => None,
        }
    }

    pub fn from_str_or_num(s: &str) -> Self {
        match s {
            "RS" => Self::Rs,
            "SOCD" => Self::Socd,
            "SOCD_KEY1" => Self::SocdKey1,
            "SOCD_KEY2" => Self::SocdKey2,
            "SOCD_BALANCE" => Self::SocdBalance,
            "OKS" => Self::Oks,
            _ => Self::None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Rs => "RS",
            Self::Socd => "SOCD",
            Self::SocdKey1 => "SOCD_KEY1",
            Self::SocdKey2 => "SOCD_KEY2",
            Self::SocdBalance => "SOCD_BALANCE",
            Self::Oks => "OKS",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "-",
            Self::Rs => "Rappy Snappy",
            Self::Socd => "Last input priority",
            Self::SocdKey1 => "Key 1 priority",
            Self::SocdKey2 => "Key 2 priority",
            Self::SocdBalance => "Neutral",
            Self::Oks => "OKS",
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroAction {
    SsTapCode = 0x01,
    SsDownCode = 0x02,
    SsUpCode = 0x03,
    SsDelayCode = 0x04,
    VialMacroExtTap = 0x05,
    VialMacroExtDown = 0x06,
    VialMacroExtUp = 0x07,
}

impl MacroAction {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::SsTapCode),
            0x02 => Some(Self::SsDownCode),
            0x03 => Some(Self::SsUpCode),
            0x04 => Some(Self::SsDelayCode),
            0x05 => Some(Self::VialMacroExtTap),
            0x06 => Some(Self::VialMacroExtDown),
            0x07 => Some(Self::VialMacroExtUp),
            _ => None,
        }
    }
}

pub fn keymap_size(rows: usize, cols: usize, layers: usize) -> usize {
    layers * rows * cols * KEYCODE_SIZE
}

pub fn keymap_offset(layer: usize, row: usize, col: usize, rows: usize, cols: usize) -> usize {
    ((layer * rows + row) * cols + col) * KEYCODE_SIZE
}

pub const DEFAULT_LED_CHANNEL_GAIN: [f32; 3] = [1.0, 0.23, 0.27];

fn led_gain_store() -> &'static RwLock<[f32; 3]> {
    static GAIN: OnceLock<RwLock<[f32; 3]>> = OnceLock::new();
    GAIN.get_or_init(|| RwLock::new(DEFAULT_LED_CHANNEL_GAIN))
}

pub fn get_led_gain() -> [f32; 3] {
    led_gain_store()
        .read()
        .map(|g| *g)
        .unwrap_or(DEFAULT_LED_CHANNEL_GAIN)
}

pub fn set_led_gain(gain: [f32; 3]) {
    if let Ok(mut g) = led_gain_store().write() {
        *g = gain;
    }
}

#[derive(Serialize, Deserialize)]
struct LedGainFile {
    r: f32,
    g: f32,
    b: f32,
}

pub fn load_led_gain(path: &Path) {
    if let Ok(raw) = std::fs::read_to_string(path) {
        let stripped = raw.trim_start_matches('\u{feff}');
        if let Ok(parsed) = serde_json::from_str::<LedGainFile>(stripped) {
            set_led_gain([
                parsed.r.clamp(0.01, 1.0),
                parsed.g.clamp(0.01, 1.0),
                parsed.b.clamp(0.01, 1.0),
            ]);
        }
    }
}

pub fn save_led_gain(path: &Path, gain: [f32; 3]) -> Result<(), String> {
    set_led_gain(gain);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = LedGainFile {
        r: (gain[0] * 1000.0).round() / 1000.0,
        g: (gain[1] * 1000.0).round() / 1000.0,
        b: (gain[2] * 1000.0).round() / 1000.0,
    };
    let text = serde_json::to_string_pretty(&body).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

fn apply_gain(value: u8, gain: f32) -> u8 {
    ((value as f32 * gain).round() as i32).clamp(0, 255) as u8
}

pub fn encode_rgb_with_gain(r: u8, g: u8, b: u8, gain: [f32; 3]) -> [u8; 3] {
    [
        apply_gain(r, gain[0]),
        apply_gain(g, gain[1]),
        apply_gain(b, gain[2]),
    ]
}

pub fn encode_rgb(r: u8, g: u8, b: u8) -> [u8; 3] {
    encode_rgb_with_gain(r, g, b, get_led_gain())
}

pub fn decode_rgb_with_gain(data: &[u8], gain: [f32; 3]) -> (u8, u8, u8) {
    if data.len() < 3 {
        return (0, 0, 0);
    }
    let inv = |v: u8, g: f32| -> u8 {
        if g > 0.0 {
            ((v as f32 / g).round() as i32).clamp(0, 255) as u8
        } else {
            v
        }
    };
    (
        inv(data[0], gain[0]),
        inv(data[1], gain[1]),
        inv(data[2], gain[2]),
    )
}

pub fn decode_rgb(data: &[u8]) -> (u8, u8, u8) {
    decode_rgb_with_gain(data, get_led_gain())
}

pub fn travel_to_mm(raw: u16) -> f32 {
    ((raw as f32 * TRAVEL_UNIT_MM) * 100.0).round() / 100.0
}

pub fn mm_to_travel(mm: f32) -> u16 {
    let raw = (mm / TRAVEL_UNIT_MM).round();
    raw.clamp(0.0, TRAVEL_MAX_RAW as f32) as u16
}

pub fn travel_bytes(mm: f32) -> [u8; 2] {
    mm_to_travel(mm).to_be_bytes()
}

pub fn travel_from_bytes(data: &[u8]) -> f32 {
    if data.len() < 2 {
        return 0.0;
    }
    travel_to_mm(u16::from_be_bytes([data[0], data[1]]))
}

pub fn build(cmd: Cmd, payload: &[u8]) -> Result<[u8; REPORT_SIZE], String> {
    if payload.len() > MAX_PAYLOAD {
        return Err(format!("payload {} exceeds {}", payload.len(), MAX_PAYLOAD));
    }
    let mut buf = [0u8; REPORT_SIZE];
    buf[0] = cmd as u8;
    buf[PAYLOAD_OFFSET..PAYLOAD_OFFSET + payload.len()].copy_from_slice(payload);
    Ok(buf)
}

pub fn build_vendor(cmd: Cmd, sub: Vendor, payload: &[u8]) -> Result<[u8; REPORT_SIZE], String> {
    if payload.len() + 2 > MAX_PAYLOAD {
        return Err(format!(
            "payload {} exceeds {}",
            payload.len() + 2,
            MAX_PAYLOAD
        ));
    }
    let mut buf = [0u8; REPORT_SIZE];
    buf[0] = cmd as u8;
    buf[PAYLOAD_OFFSET] = CUSTOM_CHANNEL;
    buf[PAYLOAD_OFFSET + 1] = sub as u8;
    buf[PAYLOAD_OFFSET + 2..PAYLOAD_OFFSET + 2 + payload.len()].copy_from_slice(payload);
    Ok(buf)
}

pub fn build_buffer_read(cmd: Cmd, offset: u16, size: u8) -> Result<[u8; REPORT_SIZE], String> {
    if size as usize > MAX_BUFFER_CHUNK {
        return Err(format!("size {} exceeds {}", size, MAX_BUFFER_CHUNK));
    }
    let [hi, lo] = offset.to_be_bytes();
    build(cmd, &[hi, lo, size])
}

pub fn build_buffer_write(cmd: Cmd, offset: u16, data: &[u8]) -> Result<[u8; REPORT_SIZE], String> {
    if data.len() > MAX_BUFFER_CHUNK {
        return Err(format!("data {} exceeds {}", data.len(), MAX_BUFFER_CHUNK));
    }
    let [hi, lo] = offset.to_be_bytes();
    let mut buf = [0u8; REPORT_SIZE];
    buf[0] = cmd as u8;
    buf[PAYLOAD_OFFSET] = hi;
    buf[PAYLOAD_OFFSET + 1] = lo;
    buf[PAYLOAD_OFFSET + 2] = data.len() as u8;
    buf[PAYLOAD_OFFSET + 3..PAYLOAD_OFFSET + 3 + data.len()].copy_from_slice(data);
    Ok(buf)
}

#[derive(Debug, Clone)]
pub struct Reply {
    pub raw: [u8; REPORT_SIZE],
}

impl Reply {
    pub fn new(raw: [u8; REPORT_SIZE]) -> Self {
        Self { raw }
    }

    pub fn command_id(&self) -> u8 {
        self.raw[0]
    }

    pub fn payload(&self) -> &[u8] {
        &self.raw[PAYLOAD_OFFSET..]
    }

    pub fn buffer_data(&self) -> &[u8] {
        let size = self.raw[PAYLOAD_OFFSET + 2] as usize;
        let start = PAYLOAD_OFFSET + BUFFER_HEADER;
        let end = (start + size).min(REPORT_SIZE);
        &self.raw[start..end]
    }

    pub fn is_unhandled(&self) -> bool {
        self.command_id() == Cmd::Unhandled as u8
    }

    pub fn is_data_reporting(&self) -> bool {
        self.raw[0..3] == DATA_REPORTING_PREFIX
    }
}

pub struct EffectMeta {
    pub id: u8,
    pub name: &'static str,
    pub uses_color: bool,
    pub animated: bool,
}

pub const EFFECTS: &[EffectMeta] = &[
    EffectMeta {
        id: 0,
        name: "Close",
        uses_color: false,
        animated: false,
    },
    EffectMeta {
        id: 1,
        name: "Customization",
        uses_color: true,
        animated: false,
    },
    EffectMeta {
        id: 2,
        name: "Monochromatic Constant Brightness",
        uses_color: true,
        animated: false,
    },
    EffectMeta {
        id: 3,
        name: "Focus",
        uses_color: true,
        animated: false,
    },
    EffectMeta {
        id: 4,
        name: "Rainbow static decreasing up and down",
        uses_color: true,
        animated: false,
    },
    EffectMeta {
        id: 5,
        name: "Rainbow static decreasing left and right",
        uses_color: true,
        animated: false,
    },
    EffectMeta {
        id: 6,
        name: "Monochromatic Breathing",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 7,
        name: "Ribbon fluttering 1",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 8,
        name: "Ribbon fluttering 2",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 9,
        name: "Rotating Belt 1",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 11,
        name: "Rotating Belt 2",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 13,
        name: "Spectrum Cycle",
        uses_color: false,
        animated: true,
    },
    EffectMeta {
        id: 19,
        name: "Colorful Swirls 1",
        uses_color: false,
        animated: true,
    },
    EffectMeta {
        id: 23,
        name: "Colorful Swirls 2",
        uses_color: false,
        animated: true,
    },
    EffectMeta {
        id: 25,
        name: "Christmas",
        uses_color: false,
        animated: false,
    },
    EffectMeta {
        id: 26,
        name: "Spectrum Breathing",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 28,
        name: "Spectrum Floating",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 30,
        name: "Digital Rain",
        uses_color: false,
        animated: false,
    },
    EffectMeta {
        id: 31,
        name: "Monochromatic Lighting Up",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 36,
        name: "Crucifix",
        uses_color: true,
        animated: true,
    },
    EffectMeta {
        id: 39,
        name: "Fingertip Rainbow",
        uses_color: false,
        animated: true,
    },
];

pub fn effect_meta(id: u8) -> Option<&'static EffectMeta> {
    EFFECTS.iter().find(|e| e.id == id)
}
