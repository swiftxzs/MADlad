use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

#[allow(dead_code)]
pub const VENDOR_ID: u16 = 0x373B;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardSpec {
    pub product_id: u16,
    pub name: String,
    pub rows: usize,
    pub cols: usize,
    pub layers: usize,
    pub bootloader_id: u16,
    pub verified: bool,
}

impl BoardSpec {
    pub const fn total_keys(&self) -> usize {
        self.rows * self.cols
    }

    pub fn form_factor(&self) -> &'static str {
        if self.cols <= 8 {
            "macropad"
        } else if self.cols <= 14 {
            "60"
        } else {
            "65"
        }
    }
}

struct BoardDef {
    product_id: u16,
    name: &'static str,
    rows: usize,
    cols: usize,
    layers: usize,
    bootloader_id: u16,
    verified: bool,
}

const BOARD_DEFS: &[BoardDef] = &[
    // -- 60% family, 5x14 --
    BoardDef {
        product_id: 0x1053,
        name: "MAD60 HE",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x201F,
        verified: true,
    },
    BoardDef {
        product_id: 0x1054,
        name: "MAD60 HE RGB",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2020,
        verified: true,
    },
    BoardDef {
        product_id: 0x1055,
        name: "MAD60 HE Ultra",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2021,
        verified: true,
    },
    BoardDef {
        product_id: 0x1056,
        name: "MAD60 HE Limited",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2022,
        verified: true,
    },
    BoardDef {
        product_id: 0x10AD,
        name: "MAD60 Pro",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2053,
        verified: true,
    },
    BoardDef {
        product_id: 0x1120,
        name: "MAD60 HE V2",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x210B,
        verified: true,
    },
    BoardDef {
        product_id: 0x10F6,
        name: "MAD Light 60 HE",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2085,
        verified: true,
    },
    BoardDef {
        product_id: 0x110B,
        name: "MAD63 HE",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2102,
        verified: true,
    },
    BoardDef {
        product_id: 0x112A,
        name: "Z60",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2115,
        verified: true,
    },
    // -- 65% / 68 family, 5x15 --
    BoardDef {
        product_id: 0x1057,
        name: "MAD68 HE",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2023,
        verified: true,
    },
    BoardDef {
        product_id: 0x1058,
        name: "MAD68 HE RGB",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2024,
        verified: true,
    },
    BoardDef {
        product_id: 0x1059,
        name: "MAD68 HE Ultra",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2025,
        verified: true,
    },
    BoardDef {
        product_id: 0x105A,
        name: "MAD68 HE Limited",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2026,
        verified: true,
    },
    BoardDef {
        product_id: 0x10A7,
        name: "MAD68 R",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x204E,
        verified: true,
    },
    BoardDef {
        product_id: 0x10D6,
        name: "MAD68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2075,
        verified: true,
    },
    BoardDef {
        product_id: 0x1123,
        name: "MAD68 HE V2",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x210E,
        verified: true,
    },
    BoardDef {
        product_id: 0x1144,
        name: "MAD Light 68 HE",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x212D,
        verified: true,
    },
    BoardDef {
        product_id: 0x1136,
        name: "Z68",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2121,
        verified: true,
    },
    BoardDef {
        product_id: 0x1139,
        name: "MAG68",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2124,
        verified: true,
    },
    BoardDef {
        product_id: 0x10A3,
        name: "NANO68",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x204A,
        verified: true,
    },
    BoardDef {
        product_id: 0x10A9,
        name: "FIRE68",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2050,
        verified: true,
    },
    BoardDef {
        product_id: 0x10AA,
        name: "FIRE68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2051,
        verified: true,
    },
    BoardDef {
        product_id: 0x10A4,
        name: "NANO68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x204B,
        verified: true,
    },
    BoardDef {
        product_id: 0x10AB,
        name: "FIRE68 Ultra",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2052,
        verified: true,
    },
    // -- macropad, 5x6 --
    BoardDef {
        product_id: 0x107D,
        name: "MAD Smart",
        rows: 5,
        cols: 6,
        layers: 4,
        bootloader_id: 0x2035,
        verified: true,
    },
    BoardDef {
        product_id: 0x105C,
        name: "MAD 68 Limit",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2027,
        verified: true,
    },
    BoardDef {
        product_id: 0x105D,
        name: "MAD 60 Limit",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2028,
        verified: true,
    },
    BoardDef {
        product_id: 0x1077,
        name: "FIRE 68 Ultra Limit",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2031,
        verified: true,
    },
    BoardDef {
        product_id: 0x107E,
        name: "MAD SMART",
        rows: 5,
        cols: 6,
        layers: 4,
        bootloader_id: 0x2036,
        verified: true,
    },
    BoardDef {
        product_id: 0x10A5,
        name: "NANO 68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x204C,
        verified: true,
    },
    BoardDef {
        product_id: 0x10AE,
        name: "MAD 68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2054,
        verified: true,
    },
    BoardDef {
        product_id: 0x10B8,
        name: "MAD 68 LIGHT",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2061,
        verified: true,
    },
    BoardDef {
        product_id: 0x10B9,
        name: "MAD 68 LIGHT",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2062,
        verified: true,
    },
    BoardDef {
        product_id: 0x10BA,
        name: "MAD 60 LIGHT",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x205E,
        verified: true,
    },
    BoardDef {
        product_id: 0x10BB,
        name: "MAD 60 LIGHT",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2060,
        verified: true,
    },
    // Unverified until hardware-confirmed: listed as 15 cols despite "MAD 60 Pro" naming.
    BoardDef {
        product_id: 0x10BC,
        name: "MAD 60 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2063,
        verified: false,
    },
    BoardDef {
        product_id: 0x10BD,
        name: "MAD 68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2064,
        verified: true,
    },
    BoardDef {
        product_id: 0x10C5,
        name: "NANO 68",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x206A,
        verified: true,
    },
    BoardDef {
        product_id: 0x10D7,
        name: "MAD 68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2076,
        verified: true,
    },
    BoardDef {
        product_id: 0x1103,
        name: "MAD 60 Pro",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x208E,
        verified: true,
    },
    BoardDef {
        product_id: 0x1104,
        name: "MAD 60 Pro",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x208F,
        verified: true,
    },
    BoardDef {
        product_id: 0x1105,
        name: "MAD 60 Pro",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2090,
        verified: true,
    },
    BoardDef {
        product_id: 0x1108,
        name: "MAD 68 Pro",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2091,
        verified: true,
    },
    BoardDef {
        product_id: 0x110A,
        name: "MAD 60 Pro",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2101,
        verified: true,
    },
    BoardDef {
        product_id: 0x1121,
        name: "MAD60 HE V2 RGB",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x210B,
        verified: true,
    },
    BoardDef {
        product_id: 0x1122,
        name: "MAD60 HE V2 Ultra",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x210B,
        verified: true,
    },
    BoardDef {
        product_id: 0x1124,
        name: "MAD68 HE V2 RGB",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x210F,
        verified: true,
    },
    BoardDef {
        product_id: 0x1125,
        name: "MAD68 HE V2 Ultra",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2110,
        verified: true,
    },
    BoardDef {
        product_id: 0x112B,
        name: "Z60 Ultra",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2116,
        verified: true,
    },
    BoardDef {
        product_id: 0x112C,
        name: "Z60 Ultra",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2117,
        verified: true,
    },
    BoardDef {
        product_id: 0x1137,
        name: "Z68 Ultra",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2122,
        verified: true,
    },
    BoardDef {
        product_id: 0x1138,
        name: "Z68 Ultra",
        rows: 5,
        cols: 15,
        layers: 4,
        bootloader_id: 0x2123,
        verified: true,
    },
    BoardDef {
        product_id: 0x11C2,
        name: "MAD 60 RGB V2",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2179,
        verified: true,
    },
    BoardDef {
        product_id: 0x1202,
        name: "MAD 60 RGB",
        rows: 5,
        cols: 14,
        layers: 4,
        bootloader_id: 0x2195,
        verified: true,
    },
];

pub fn board_count() -> usize {
    BOARD_DEFS.len()
}

pub fn default_board() -> BoardSpec {
    lookup(0x1058).expect("MAD68 HE RGB in table")
}

pub fn is_known_pid(pid: u16) -> bool {
    BOARD_DEFS.iter().any(|b| b.product_id == pid)
}

pub fn is_bootloader_pid(pid: u16) -> bool {
    BOARD_DEFS.iter().any(|b| b.bootloader_id == pid)
}

pub fn lookup(product_id: u16) -> Option<BoardSpec> {
    BOARD_DEFS
        .iter()
        .find(|b| b.product_id == product_id)
        .map(|b| BoardSpec {
            product_id: b.product_id,
            name: b.name.to_string(),
            rows: b.rows,
            cols: b.cols,
            layers: b.layers,
            bootloader_id: b.bootloader_id,
            verified: b.verified,
        })
}

/// Infers matrix column count for an unlisted board from its USB product string.
///
/// Matches `"SMART"` -> 6, standalone `60` / `63` -> 14, standalone `65` / `68` -> 15,
/// falling back to `default_board().cols` (15) when the name carries no size clue.
pub fn guess_cols(product_string: Option<&str>) -> usize {
    let Some(raw) = product_string else {
        return default_board().cols;
    };
    let upper = raw.to_ascii_uppercase();
    if upper.contains("SMART") {
        return 6;
    }
    let bytes = upper.as_bytes();
    let mut i = 0;
    let mut saw_65_68 = false;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            match &upper[start..i] {
                "60" | "63" => return 14,
                "65" | "68" => saw_65_68 = true,
                _ => {}
            }
        } else {
            i += 1;
        }
    }
    if saw_65_68 {
        15
    } else {
        default_board().cols
    }
}

pub fn describe(product_id: u16, product_string: Option<&str>) -> BoardSpec {
    if let Some(spec) = lookup(product_id) {
        return spec;
    }
    let def = default_board();
    BoardSpec {
        product_id,
        name: format!("Unrecognised board ({:#06x})", product_id),
        rows: def.rows,
        cols: guess_cols(product_string),
        layers: def.layers,
        bootloader_id: 0,
        verified: false,
    }
}

fn unlocked_store() -> &'static RwLock<BTreeSet<u16>> {
    static UNLOCKED: OnceLock<RwLock<BTreeSet<u16>>> = OnceLock::new();
    UNLOCKED.get_or_init(|| RwLock::new(BTreeSet::new()))
}

pub fn is_unlocked(product_id: u16) -> bool {
    unlocked_store()
        .read()
        .map(|s| s.contains(&product_id))
        .unwrap_or(false)
}

pub fn unlock(product_id: u16, on: bool) {
    if let Ok(mut s) = unlocked_store().write() {
        if on {
            s.insert(product_id);
        } else {
            s.remove(&product_id);
        }
    }
}

#[derive(Serialize, Deserialize)]
struct UnlockedFile {
    unlocked: Vec<serde_json::Value>,
}

pub fn load_unlocked(path: &Path) {
    let Ok(mut s) = unlocked_store().write() else {
        return;
    };
    s.clear();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return;
    };
    let stripped = raw.trim_start_matches('\u{feff}');
    let Ok(parsed) = serde_json::from_str::<UnlockedFile>(stripped) else {
        return;
    };
    for v in parsed.unlocked {
        if let Some(n) = v.as_u64() {
            if let Ok(pid) = u16::try_from(n) {
                s.insert(pid);
            }
        } else if let Some(txt) = v.as_str() {
            let trimmed = txt.trim();
            let parsed_id = if let Some(hex_part) = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
            {
                u16::from_str_radix(hex_part, 16).ok()
            } else {
                trimmed.parse::<u16>().ok()
            };
            if let Some(pid) = parsed_id {
                s.insert(pid);
            }
        }
    }
}

pub fn save_unlocked(path: &Path) -> Result<(), String> {
    let ids: Vec<String> = unlocked_store()
        .read()
        .map(|s| s.iter().map(|pid| format!("{:#06x}", pid)).collect())
        .unwrap_or_default();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::json!({ "unlocked": ids });
    let text = serde_json::to_string_pretty(&body).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}
