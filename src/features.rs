use serde::{Deserialize, Serialize};

use crate::protocol::{AdvancedKeyMode, MacroAction};

pub const DKS_ACTION_COUNT: usize = 4;
pub const DKS_ACTION_SIZE: usize = 4;
pub const DKS_STATUS_BITS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DksAction {
    #[serde(default)]
    pub status: u16,
    #[serde(default)]
    pub keycode: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bits: Vec<u8>,
}

impl DksAction {
    pub fn from_keycode(keycode: u16, status: u16) -> Self {
        let bits = (0..DKS_STATUS_BITS)
            .map(|i| ((status >> i) & 1) as u8)
            .collect();
        Self {
            status,
            keycode,
            bits,
        }
    }

    pub fn sync_bits(&mut self) {
        self.bits = (0..DKS_STATUS_BITS)
            .map(|i| ((self.status >> i) & 1) as u8)
            .collect();
    }

    pub fn toggle_stage(&mut self, bit: usize) {
        if bit < DKS_STATUS_BITS {
            self.status ^= 1 << bit;
            self.sync_bits();
        }
    }

    pub fn from_bytes(data: &[u8]) -> Self {
        if data.len() < 4 {
            return Self::from_keycode(0, 0);
        }
        let status = u16::from_be_bytes([data[0], data[1]]);
        let key_class = data[2] as u16;
        let key_id = data[3] as u16;
        Self::from_keycode((key_class << 8) | key_id, status)
    }

    pub fn to_bytes(&self) -> [u8; 4] {
        let [s_hi, s_lo] = self.status.to_be_bytes();
        let kc_hi = ((self.keycode >> 8) & 0xFF) as u8;
        let kc_lo = (self.keycode & 0xFF) as u8;
        [s_hi, s_lo, kc_hi, kc_lo]
    }

    pub fn is_empty(&self) -> bool {
        self.status == 0 && self.keycode == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dks {
    pub index: u8,
    pub actions: Vec<DksAction>,
}

impl Dks {
    pub fn empty(index: u8) -> Self {
        Self {
            index,
            actions: (0..DKS_ACTION_COUNT)
                .map(|_| DksAction::from_keycode(0, 0))
                .collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.actions.iter().all(|a| a.is_empty())
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(DKS_ACTION_COUNT * DKS_ACTION_SIZE);
        for i in 0..DKS_ACTION_COUNT {
            if let Some(a) = self.actions.get(i) {
                out.extend_from_slice(&a.to_bytes());
            } else {
                out.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
        out
    }

    pub fn from_bytes(index: u8, data: &[u8]) -> Self {
        let actions = (0..DKS_ACTION_COUNT)
            .map(|i| {
                let start = i * DKS_ACTION_SIZE;
                if start + DKS_ACTION_SIZE <= data.len() {
                    DksAction::from_bytes(&data[start..start + DKS_ACTION_SIZE])
                } else {
                    DksAction::from_keycode(0, 0)
                }
            })
            .collect();
        Self { index, actions }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvancedKey {
    pub index: u8,
    #[serde(default = "default_ak_mode")]
    pub mode: String,
    #[serde(default)]
    pub id: u8,
    #[serde(default)]
    pub rs_apc_lv: u16,
    #[serde(default)]
    pub gapc_sw: u8,
    #[serde(default)]
    pub rt_sw: u8,
    #[serde(default)]
    pub key1_row: u8,
    #[serde(default)]
    pub key1_col: u8,
    #[serde(default)]
    pub key2_row: u8,
    #[serde(default)]
    pub key2_col: u8,
    #[serde(default)]
    pub layer: u8,
}

fn default_ak_mode() -> String {
    "NONE".to_string()
}

impl AdvancedKey {
    pub fn empty(index: u8) -> Self {
        Self {
            index,
            mode: "NONE".to_string(),
            id: 0,
            rs_apc_lv: 0,
            gapc_sw: 0,
            rt_sw: 0,
            key1_row: 0,
            key1_col: 0,
            key2_row: 0,
            key2_col: 0,
            layer: 0,
        }
    }

    pub fn mode_enum(&self) -> AdvancedKeyMode {
        AdvancedKeyMode::from_str_or_num(&self.mode)
    }

    pub fn is_active(&self) -> bool {
        self.mode_enum() != AdvancedKeyMode::None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LightInfo {
    #[serde(default)]
    pub effect: u8,
    #[serde(default)]
    pub speed: u8,
    #[serde(default)]
    pub r: u8,
    #[serde(default)]
    pub g: u8,
    #[serde(default)]
    pub b: u8,
    #[serde(default)]
    pub brightness: u8,
}

impl LightInfo {
    #[allow(dead_code)]
    pub fn color_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BoxLight {
    #[serde(default)]
    pub mode: u8,
    #[serde(default)]
    pub colorful: u8,
    #[serde(default)]
    pub brightness: u8,
    #[serde(default)]
    pub speed: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapDance {
    pub index: u8,
    #[serde(default)]
    pub tap: u16,
    #[serde(default)]
    pub hold: u16,
    #[serde(default = "default_timer_ms")]
    pub timer_ms: u16,
}

fn default_timer_ms() -> u16 {
    200
}

impl TapDance {
    pub fn empty(index: u8) -> Self {
        Self {
            index,
            tap: 0,
            hold: 0,
            timer_ms: 200,
        }
    }

    pub fn is_active(&self) -> bool {
        self.tap != 0 || self.hold != 0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DeadBand {
    #[serde(default)]
    pub top_mm: f32,
    #[serde(default)]
    pub bottom_mm: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct KeyboardFeature {
    #[serde(default)]
    pub rgb_area: u8,
    #[serde(default)]
    pub wasd_switch: u8,
    #[serde(default)]
    pub mac_switch: u8,
    #[serde(default)]
    pub win_lock: u8,
    #[serde(default)]
    pub nkro_switch: u8,
}

// Macros

pub const MACRO_ESCAPE: u8 = 0x01;
pub const MACRO_TERMINATOR: u8 = 0x00;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStep {
    pub kind: String, // "text" | "tap" | "down" | "up" | "delay"
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub keycode: u16,
    #[serde(default)]
    pub delay_ms: u32,
}

impl MacroStep {
    pub fn text(s: impl Into<String>) -> Self {
        Self {
            kind: "text".into(),
            text: s.into(),
            keycode: 0,
            delay_ms: 0,
        }
    }

    pub fn delay(ms: u32) -> Self {
        Self {
            kind: "delay".into(),
            text: String::new(),
            keycode: 0,
            delay_ms: ms,
        }
    }

    pub fn key(kind: &str, keycode: u16) -> Self {
        Self {
            kind: kind.to_string(),
            text: String::new(),
            keycode,
            delay_ms: 0,
        }
    }
}

fn decode_delay(b1: u8, b2: u8) -> u32 {
    (b1.saturating_sub(1) as u32) + (b2.saturating_sub(1) as u32) * 255
}

fn encode_delay(ms: u32) -> [u8; 2] {
    // decode_delay maps b1, b2 in 1..=255 to 0..=65024 (254 + 254 * 255).
    // Clamping higher wraps ((clamped / 255) + 1) as u8 to 0x00 (MACRO_TERMINATOR).
    let clamped = ms.min(254 * 255 + 254);
    [((clamped % 255) + 1) as u8, ((clamped / 255) + 1) as u8]
}

pub fn decode_macro(data: &[u8]) -> Vec<MacroStep> {
    let mut steps = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        if b != MACRO_ESCAPE {
            text.push(b as char);
            i += 1;
            continue;
        }
        if !text.is_empty() {
            steps.push(MacroStep::text(std::mem::take(&mut text)));
        }
        if i + 1 >= data.len() {
            break;
        }
        let Some(action) = MacroAction::from_u8(data[i + 1]) else {
            i += 2;
            continue;
        };
        match action {
            MacroAction::SsTapCode | MacroAction::SsDownCode | MacroAction::SsUpCode
                if i + 2 < data.len() =>
            {
                let kind = match action {
                    MacroAction::SsTapCode => "tap",
                    MacroAction::SsDownCode => "down",
                    MacroAction::SsUpCode => "up",
                    _ => unreachable!(),
                };
                steps.push(MacroStep::key(kind, data[i + 2] as u16));
                i += 3;
            }
            MacroAction::VialMacroExtTap
            | MacroAction::VialMacroExtDown
            | MacroAction::VialMacroExtUp
                if i + 3 < data.len() =>
            {
                let kind = match action {
                    MacroAction::VialMacroExtTap => "tap",
                    MacroAction::VialMacroExtDown => "down",
                    MacroAction::VialMacroExtUp => "up",
                    _ => unreachable!(),
                };
                let kc = (data[i + 2] as u16) | ((data[i + 3] as u16) << 8);
                steps.push(MacroStep::key(kind, kc));
                i += 4;
            }
            MacroAction::SsDelayCode if i + 3 < data.len() => {
                steps.push(MacroStep::delay(decode_delay(data[i + 2], data[i + 3])));
                i += 4;
            }
            _ => {
                // Truncated escape sequence at the end of the buffer; stop instead of
                // interpreting remaining argument bytes as literal text.
                break;
            }
        }
    }
    if !text.is_empty() {
        steps.push(MacroStep::text(text));
    }
    steps
}

pub fn encode_macro(steps: &[MacroStep]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for s in steps {
        match s.kind.as_str() {
            "text" => {
                for ch in s.text.chars() {
                    let code = ch as u32;
                    if code == MACRO_ESCAPE as u32 || code == MACRO_TERMINATOR as u32 || code > 0x7F
                    {
                        return Err(format!(
                            "macro text cannot contain byte {:#04x}; use a tap step",
                            code
                        ));
                    }
                    out.push(code as u8);
                }
            }
            "delay" => {
                out.push(MACRO_ESCAPE);
                out.push(MacroAction::SsDelayCode as u8);
                out.extend_from_slice(&encode_delay(s.delay_ms));
            }
            "tap" | "down" | "up" => {
                if s.keycode == 0 {
                    return Err("macro keycode cannot be 0x0000 (NUL terminator)".to_string());
                }
                if s.keycode > 0xFF {
                    let lo = (s.keycode & 0xFF) as u8;
                    let hi = ((s.keycode >> 8) & 0xFF) as u8;
                    if lo == MACRO_TERMINATOR || hi == MACRO_TERMINATOR {
                        return Err(format!(
                            "extended macro keycode {:#06x} contains 0x00 byte (NUL terminator)",
                            s.keycode
                        ));
                    }
                    let op = match s.kind.as_str() {
                        "tap" => MacroAction::VialMacroExtTap,
                        "down" => MacroAction::VialMacroExtDown,
                        "up" => MacroAction::VialMacroExtUp,
                        _ => unreachable!(),
                    };
                    out.push(MACRO_ESCAPE);
                    out.push(op as u8);
                    out.push(lo);
                    out.push(hi);
                } else {
                    let op = match s.kind.as_str() {
                        "tap" => MacroAction::SsTapCode,
                        "down" => MacroAction::SsDownCode,
                        "up" => MacroAction::SsUpCode,
                        _ => unreachable!(),
                    };
                    out.push(MACRO_ESCAPE);
                    out.push(op as u8);
                    out.push((s.keycode & 0xFF) as u8);
                }
            }
            other => return Err(format!("unknown macro step kind {:?}", other)),
        }
    }
    Ok(out)
}

pub fn split_macro_buffer(buffer: &[u8], count: usize) -> Vec<Vec<u8>> {
    let mut macros = Vec::with_capacity(count);
    let mut start = 0;
    for _ in 0..count {
        if start >= buffer.len() {
            macros.push(Vec::new());
            continue;
        }
        if let Some(rel) = buffer[start..].iter().position(|&b| b == MACRO_TERMINATOR) {
            let end = start + rel;
            macros.push(buffer[start..end].to_vec());
            start = end + 1;
        } else {
            macros.push(buffer[start..].to_vec());
            start = buffer.len();
        }
    }
    while macros.len() < count {
        macros.push(Vec::new());
    }
    macros
}
