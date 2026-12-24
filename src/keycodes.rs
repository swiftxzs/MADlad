pub fn basic_name(kc: u16) -> Option<&'static str> {
    match kc {
        0x00 => Some("XXXX"),
        0x01 => Some("----"),
        0x04 => Some("A"),
        0x05 => Some("B"),
        0x06 => Some("C"),
        0x07 => Some("D"),
        0x08 => Some("E"),
        0x09 => Some("F"),
        0x0A => Some("G"),
        0x0B => Some("H"),
        0x0C => Some("I"),
        0x0D => Some("J"),
        0x0E => Some("K"),
        0x0F => Some("L"),
        0x10 => Some("M"),
        0x11 => Some("N"),
        0x12 => Some("O"),
        0x13 => Some("P"),
        0x14 => Some("Q"),
        0x15 => Some("R"),
        0x16 => Some("S"),
        0x17 => Some("T"),
        0x18 => Some("U"),
        0x19 => Some("V"),
        0x1A => Some("W"),
        0x1B => Some("X"),
        0x1C => Some("Y"),
        0x1D => Some("Z"),
        0x1E => Some("1"),
        0x1F => Some("2"),
        0x20 => Some("3"),
        0x21 => Some("4"),
        0x22 => Some("5"),
        0x23 => Some("6"),
        0x24 => Some("7"),
        0x25 => Some("8"),
        0x26 => Some("9"),
        0x27 => Some("0"),
        0x28 => Some("Enter"),
        0x29 => Some("Esc"),
        0x2A => Some("Bspc"),
        0x2B => Some("Tab"),
        0x2C => Some("Space"),
        0x2D => Some("-"),
        0x2E => Some("="),
        0x2F => Some("["),
        0x30 => Some("]"),
        0x31 => Some("\\"),
        0x32 => Some("ISO #"),
        0x33 => Some(";"),
        0x34 => Some("'"),
        0x35 => Some("`"),
        0x36 => Some(","),
        0x37 => Some("."),
        0x38 => Some("/"),
        0x39 => Some("Caps"),
        0x3A => Some("F1"),
        0x3B => Some("F2"),
        0x3C => Some("F3"),
        0x3D => Some("F4"),
        0x3E => Some("F5"),
        0x3F => Some("F6"),
        0x40 => Some("F7"),
        0x41 => Some("F8"),
        0x42 => Some("F9"),
        0x43 => Some("F10"),
        0x44 => Some("F11"),
        0x45 => Some("F12"),
        0x46 => Some("PrtSc"),
        0x47 => Some("ScrLk"),
        0x48 => Some("Pause"),
        0x49 => Some("Ins"),
        0x4A => Some("Home"),
        0x4B => Some("PgUp"),
        0x4C => Some("Del"),
        0x4D => Some("End"),
        0x4E => Some("PgDn"),
        0x4F => Some("Rgt"),
        0x50 => Some("Lft"),
        0x51 => Some("Dn"),
        0x52 => Some("Up"),
        0x53 => Some("NumLk"),
        0x54 => Some("Num /"),
        0x55 => Some("Num *"),
        0x56 => Some("Num -"),
        0x57 => Some("Num +"),
        0x58 => Some("Num Enter"),
        0x59 => Some("Num 1"),
        0x5A => Some("Num 2"),
        0x5B => Some("Num 3"),
        0x5C => Some("Num 4"),
        0x5D => Some("Num 5"),
        0x5E => Some("Num 6"),
        0x5F => Some("Num 7"),
        0x60 => Some("Num 8"),
        0x61 => Some("Num 9"),
        0x62 => Some("Num 0"),
        0x63 => Some("Num ."),
        0x64 => Some("ISO \\"),
        0x65 => Some("App"),
        0x68 => Some("F13"),
        0x69 => Some("F14"),
        0x6A => Some("F15"),
        0x6B => Some("F16"),
        0x6C => Some("F17"),
        0x6D => Some("F18"),
        0x6E => Some("F19"),
        0x6F => Some("F20"),
        0x70 => Some("F21"),
        0x71 => Some("F22"),
        0x72 => Some("F23"),
        0x73 => Some("F24"),
        0xA5 => Some("Pwr"),
        0xA6 => Some("Sleep"),
        0xA7 => Some("Wake"),
        0xA8 => Some("Mute"),
        0xA9 => Some("Vol+"),
        0xAA => Some("Vol-"),
        0xAB => Some("Next"),
        0xAC => Some("Prev"),
        0xAD => Some("MStop"),
        0xAE => Some("Play"),
        0xAF => Some("Media"),
        0xB0 => Some("Eject"),
        0xB1 => Some("Mail"),
        0xB2 => Some("Calc"),
        0xB3 => Some("MyPC"),
        0xB4 => Some("Find"),
        0xB5 => Some("WHome"),
        0xB6 => Some("WBack"),
        0xB7 => Some("WFwd"),
        0xB8 => Some("WStop"),
        0xB9 => Some("WRefr"),
        0xBA => Some("WFav"),
        0xBB => Some("FF"),
        0xBC => Some("Rew"),
        0xBD => Some("ScrBr+"),
        0xBE => Some("ScrBr-"),
        0xC1 => Some("MCtl"),
        0xC2 => Some("LPad"),
        0xCD => Some("MsUp"),
        0xCE => Some("MsDn"),
        0xCF => Some("MsLt"),
        0xD0 => Some("MsRt"),
        0xD1 => Some("Btn1"),
        0xD2 => Some("Btn2"),
        0xD3 => Some("Btn3"),
        0xD4 => Some("Btn4"),
        0xD5 => Some("Btn5"),
        0xD6 => Some("Btn6"),
        0xD7 => Some("Btn7"),
        0xD8 => Some("Btn8"),
        0xD9 => Some("WhUp"),
        0xDA => Some("WhDn"),
        0xDB => Some("WhLt"),
        0xDC => Some("WhRt"),
        0xE0 => Some("LCtl"),
        0xE1 => Some("LSft"),
        0xE2 => Some("LAlt"),
        0xE3 => Some("LGui"),
        0xE4 => Some("RCtl"),
        0xE5 => Some("RSft"),
        0xE6 => Some("RAlt"),
        0xE7 => Some("RGui"),
        _ => None,
    }
}

pub fn label(keycode: u16) -> String {
    if keycode <= 0xFF {
        if let Some(name) = basic_name(keycode) {
            return name.to_string();
        }
        return format!("{:#04x}", keycode);
    }
    if (0x7700..=0x770F).contains(&keycode) {
        return format!("M{}", keycode - 0x7700 + 1);
    }
    if let Some((short, _)) = extra_rgb_info(keycode) {
        return short.to_string();
    }
    if let Some(sk) = RGB_KEYS
        .iter()
        .chain(SIDE_KEYS.iter())
        .chain(EXPAND_KEYS.iter())
        .find(|x| x.keycode == keycode)
    {
        return sk.short.to_string();
    }
    let layer_ranges: &[(u16, &str)] = &[
        (0x5200, "TO"),
        (0x5220, "MO"),
        (0x5240, "DF"),
        (0x5260, "TG"),
        (0x5280, "OSL"),
    ];
    for &(base, prefix) in layer_ranges {
        if keycode >= base && keycode <= base + 0x1F {
            return format!("{}({})", prefix, keycode - base);
        }
    }
    format!("{:#06x}", keycode)
}

pub fn dual_legend(kc: u16) -> Option<&'static str> {
    match kc {
        0x1E => Some("!1"),
        0x1F => Some("@2"),
        0x20 => Some("#3"),
        0x21 => Some("$4"),
        0x22 => Some("%5"),
        0x23 => Some("^6"),
        0x24 => Some("&7"),
        0x25 => Some("*8"),
        0x26 => Some("(9"),
        0x27 => Some(")0"),
        0x2D => Some("_-"),
        0x2E => Some("+="),
        0x2F => Some("{["),
        0x30 => Some("}]"),
        0x31 => Some("|\\"),
        0x33 => Some(":;"),
        0x34 => Some("\"'"),
        0x35 => Some("~`"),
        0x36 => Some("<,"),
        0x37 => Some(">."),
        0x38 => Some("?/"),
        _ => None,
    }
}

pub struct SpecialKey {
    pub short: &'static str,
    pub title: &'static str,
    pub keycode: u16,
}

pub const SYSTEM_KEYS: &[SpecialKey] = &[
    SpecialKey {
        short: "Calc",
        title: "Calculator",
        keycode: 0xB2,
    },
    SpecialKey {
        short: "Mail",
        title: "Mail",
        keycode: 0xB1,
    },
    SpecialKey {
        short: "Media",
        title: "Media Player",
        keycode: 0xAF,
    },
    SpecialKey {
        short: "MyPC",
        title: "My Computer",
        keycode: 0xB3,
    },
    SpecialKey {
        short: "Find",
        title: "Search",
        keycode: 0xB4,
    },
    SpecialKey {
        short: "WHome",
        title: "Browser Home",
        keycode: 0xB5,
    },
    SpecialKey {
        short: "WBack",
        title: "Browser Back",
        keycode: 0xB6,
    },
    SpecialKey {
        short: "Fwd",
        title: "Browser Forward",
        keycode: 0xB7,
    },
    SpecialKey {
        short: "Stop",
        title: "Browser Stop",
        keycode: 0xB8,
    },
    SpecialKey {
        short: "Refr",
        title: "Refresh",
        keycode: 0xB9,
    },
    SpecialKey {
        short: "Fav",
        title: "Favourites",
        keycode: 0xBA,
    },
    SpecialKey {
        short: "ScrBr+",
        title: "Screen Brightness +",
        keycode: 0xBD,
    },
    SpecialKey {
        short: "ScrBr-",
        title: "Screen Brightness -",
        keycode: 0xBE,
    },
    SpecialKey {
        short: "Prev",
        title: "Previous Track",
        keycode: 0xAC,
    },
    SpecialKey {
        short: "Next",
        title: "Next Track",
        keycode: 0xAB,
    },
    SpecialKey {
        short: "Mute",
        title: "Mute",
        keycode: 0xA8,
    },
    SpecialKey {
        short: "Vol+",
        title: "Volume +",
        keycode: 0xA9,
    },
    SpecialKey {
        short: "Vol-",
        title: "Volume -",
        keycode: 0xAA,
    },
    SpecialKey {
        short: "MStop",
        title: "Stop",
        keycode: 0xAD,
    },
    SpecialKey {
        short: "Play",
        title: "Play / Pause",
        keycode: 0xAE,
    },
    SpecialKey {
        short: "FF",
        title: "Fast Forward",
        keycode: 0xBB,
    },
    SpecialKey {
        short: "Rew",
        title: "Rewind",
        keycode: 0xBC,
    },
    SpecialKey {
        short: "Eject",
        title: "Eject",
        keycode: 0xB0,
    },
    SpecialKey {
        short: "Pwr",
        title: "Power",
        keycode: 0xA5,
    },
    SpecialKey {
        short: "Sleep",
        title: "Sleep",
        keycode: 0xA6,
    },
    SpecialKey {
        short: "Wake",
        title: "Wake",
        keycode: 0xA7,
    },
];

/// Corrected QMK RGB keycodes (`0x7820..=0x782A`).
/// Older OpenMAD/MADlad builds emitted `0x7800..=0x780A` (single-color backlight),
/// which these RGB boards ignore; see `LEGACY_RGB` and `fix_legacy_rgb`.
pub const RGB_KEYS: &[SpecialKey] = &[
    SpecialKey {
        short: "RGB",
        title: "RGB lighting on / off",
        keycode: 0x7820,
    },
    SpecialKey {
        short: "Mode+",
        title: "Next RGB mode",
        keycode: 0x7821,
    },
    SpecialKey {
        short: "Mode-",
        title: "Previous RGB mode",
        keycode: 0x7822,
    },
    SpecialKey {
        short: "Hue+",
        title: "RGB hue +",
        keycode: 0x7823,
    },
    SpecialKey {
        short: "Hue-",
        title: "RGB hue -",
        keycode: 0x7824,
    },
    SpecialKey {
        short: "Bri+",
        title: "RGB brightness +",
        keycode: 0x7827,
    },
    SpecialKey {
        short: "Bri-",
        title: "RGB brightness -",
        keycode: 0x7828,
    },
    SpecialKey {
        short: "Spd+",
        title: "RGB effect speed +",
        keycode: 0x7829,
    },
    SpecialKey {
        short: "Spd-",
        title: "RGB effect speed -",
        keycode: 0x782A,
    },
];

/// Side-light keys offered on NANO68 boards under Light Effect.
pub const SIDE_KEYS: &[SpecialKey] = &[
    SpecialKey {
        short: "Side+",
        title: "Side light brightness +",
        keycode: 0x7E1A,
    },
    SpecialKey {
        short: "Side-",
        title: "Side light brightness -",
        keycode: 0x7E1B,
    },
    SpecialKey {
        short: "SdSpd+",
        title: "Side light speed +",
        keycode: 0x7E1C,
    },
    SpecialKey {
        short: "SdSpd-",
        title: "Side light speed -",
        keycode: 0x7E1D,
    },
    SpecialKey {
        short: "SdMd+",
        title: "Next side light mode",
        keycode: 0x7E1E,
    },
    SpecialKey {
        short: "SdMd-",
        title: "Previous side light mode",
        keycode: 0x7E1F,
    },
    SpecialKey {
        short: "SdClr+",
        title: "Next side light colour",
        keycode: 0x7E20,
    },
    SpecialKey {
        short: "SdClr-",
        title: "Previous side light colour",
        keycode: 0x7E21,
    },
];

/// Expand tab keys: transparent, layer holds, mouse cursor/buttons/wheel,
/// macOS system shortcuts, and controller firmware toggles.
pub const EXPAND_KEYS: &[SpecialKey] = &[
    SpecialKey {
        short: "None",
        title: "Unassigned: disable this key (KC_NO)",
        keycode: 0x0000,
    },
    SpecialKey {
        short: "Trans",
        title: "Transparent: use the key from the next lower layer",
        keycode: 0x0001,
    },
    SpecialKey {
        short: "ISO #",
        title: "ISO # / ~ (beside Enter)",
        keycode: 0x0032,
    },
    SpecialKey {
        short: "ISO \\",
        title: "ISO \\ / | (beside Left Shift)",
        keycode: 0x0064,
    },
    SpecialKey {
        short: "Fn1",
        title: "Win Fn: hold for the Fn1 layer",
        keycode: 0x5221,
    },
    SpecialKey {
        short: "Fn3",
        title: "Mac Fn: hold for the Fn3 layer",
        keycode: 0x5223,
    },
    SpecialKey {
        short: "MsUp",
        title: "Mouse up",
        keycode: 0x00CD,
    },
    SpecialKey {
        short: "MsDn",
        title: "Mouse down",
        keycode: 0x00CE,
    },
    SpecialKey {
        short: "MsLt",
        title: "Mouse left",
        keycode: 0x00CF,
    },
    SpecialKey {
        short: "MsRt",
        title: "Mouse right",
        keycode: 0x00D0,
    },
    SpecialKey {
        short: "Btn1",
        title: "Mouse button 1 (left)",
        keycode: 0x00D1,
    },
    SpecialKey {
        short: "Btn2",
        title: "Mouse button 2 (right)",
        keycode: 0x00D2,
    },
    SpecialKey {
        short: "Btn3",
        title: "Mouse button 3 (middle)",
        keycode: 0x00D3,
    },
    SpecialKey {
        short: "Btn4",
        title: "Mouse button 4 (back)",
        keycode: 0x00D4,
    },
    SpecialKey {
        short: "Btn5",
        title: "Mouse button 5 (forward)",
        keycode: 0x00D5,
    },
    SpecialKey {
        short: "WhUp",
        title: "Mouse wheel up",
        keycode: 0x00D9,
    },
    SpecialKey {
        short: "WhDn",
        title: "Mouse wheel down",
        keycode: 0x00DA,
    },
    SpecialKey {
        short: "WhLt",
        title: "Mouse wheel left",
        keycode: 0x00DB,
    },
    SpecialKey {
        short: "WhRt",
        title: "Mouse wheel right",
        keycode: 0x00DC,
    },
    SpecialKey {
        short: "MCtl",
        title: "Mission Control (macOS)",
        keycode: 0x00C1,
    },
    SpecialKey {
        short: "LPad",
        title: "Launchpad (macOS)",
        keycode: 0x00C2,
    },
    SpecialKey {
        short: "WASD",
        title: "Swap WASD and the arrow keys",
        keycode: 0x7E01,
    },
    SpecialKey {
        short: "Win/Mac",
        title: "Switch between Windows and Mac mode",
        keycode: 0x7E02,
    },
    SpecialKey {
        short: "WinLock",
        title: "Lock the Windows key",
        keycode: 0x7E03,
    },
    SpecialKey {
        short: "6KRO",
        title: "Switch between N-key and 6-key rollover",
        keycode: 0x7E04,
    },
];

/// Dead RGB keycodes emitted by older versions (0x7800..=0x780A -> 0x7820..=0x782A).
pub const LEGACY_RGB: &[u16] = &[
    0x7800, 0x7801, 0x7802, 0x7803, 0x7804, 0x7807, 0x7808, 0x7809, 0x780A,
];

pub fn is_legacy_rgb(kc: u16) -> bool {
    LEGACY_RGB.contains(&kc)
}

/// Rewrites any `LEGACY_RGB` keycodes (`0x7800..=0x780A`) in a raw big-endian
/// keymap buffer to their working `0x7820..=0x782A` equivalents (`kc + 0x20`).
/// Returns the updated buffer and the byte offsets of every modified keycode.
pub fn fix_legacy_rgb(keymap: &[u8]) -> (Vec<u8>, Vec<usize>) {
    let mut out = keymap.to_vec();
    let mut changed = Vec::new();
    let mut off = 0usize;
    while off + 1 < out.len() {
        let kc = u16::from_be_bytes([out[off], out[off + 1]]);
        if is_legacy_rgb(kc) {
            let fixed = (kc + 0x20).to_be_bytes();
            out[off] = fixed[0];
            out[off + 1] = fixed[1];
            changed.push(off);
        }
        off += 2;
    }
    (out, changed)
}

fn extra_rgb_info(kc: u16) -> Option<(&'static str, &'static str)> {
    match kc {
        0x7825 => Some(("Sat+", "RGB saturation +")),
        0x7826 => Some(("Sat-", "RGB saturation -")),
        _ => None,
    }
}

pub fn kc_name(kc: u16) -> String {
    if kc == 0x0000 {
        return String::new();
    }
    if kc == 0x0001 {
        return "Trans".into();
    }
    if is_legacy_rgb(kc) {
        return "!RGB".into();
    }
    if (0x5200..=0x521F).contains(&kc) {
        return format!("TO({})", kc - 0x5200);
    }
    if (0x5220..=0x523F).contains(&kc) {
        return format!("Fn{}", kc - 0x5220);
    }
    if (0x5240..=0x525F).contains(&kc) {
        return format!("DF({})", kc - 0x5240);
    }
    if (0x5260..=0x527F).contains(&kc) {
        return format!("TG({})", kc - 0x5260);
    }
    if (0x5280..=0x529F).contains(&kc) {
        return format!("OSL({})", kc - 0x5280);
    }
    if (0x7700..=0x770F).contains(&kc) {
        return format!("M{}", kc - 0x7700 + 1);
    }
    if let Some((short, _)) = extra_rgb_info(kc) {
        return short.to_string();
    }
    if let Some(sk) = RGB_KEYS
        .iter()
        .chain(SIDE_KEYS.iter())
        .chain(EXPAND_KEYS.iter())
        .chain(SYSTEM_KEYS.iter())
        .find(|x| x.keycode == kc)
    {
        return sk.short.to_string();
    }
    match kc {
        0x2A => "Back".into(),
        0x39 => "Caps".into(),
        0x46 => "PrtSc".into(),
        0x47 => "ScrLk".into(),
        0x49 => "Ins".into(),
        0x4B => "PgUp".into(),
        0x4C => "Del".into(),
        0x4E => "PgDn".into(),
        0x4F => "->".into(),
        0x50 => "<-".into(),
        0x51 => "Dn".into(),
        0x52 => "Up".into(),
        0xE0 => "LCtl".into(),
        0xE1 => "LSft".into(),
        0xE2 => "LAlt".into(),
        0xE3 => "LWin".into(),
        0xE4 => "RCtl".into(),
        0xE5 => "RSft".into(),
        0xE6 => "RAlt".into(),
        0xE7 => "RWin".into(),
        _ => basic_name(kc)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("0x{:x}", kc)),
    }
}

/// Longer descriptive label for hover tooltips on the Remap board.
pub fn kc_title(kc: u16) -> String {
    if kc == 0x0000 {
        return "Unassigned (none)".into();
    }
    if kc == 0x0001 {
        return "Transparent: uses the key from the next lower layer".into();
    }
    if is_legacy_rgb(kc) {
        let fixed = kc + 0x20;
        let target_desc = RGB_KEYS
            .iter()
            .find(|x| x.keycode == fixed)
            .map(|x| x.title)
            .unwrap_or("RGB control");
        return format!(
            "Dead legacy RGB key ({kc:#06x} -> {fixed:#06x}: {target_desc}). Click Repair RGB keys above the board."
        );
    }
    if (0x5200..=0x521F).contains(&kc) {
        return format!("Switch to layer {}", kc - 0x5200);
    }
    if (0x5220..=0x523F).contains(&kc) {
        return format!("Hold for the Fn{} layer", kc - 0x5220);
    }
    if (0x5240..=0x525F).contains(&kc) {
        return format!("Set default layer {}", kc - 0x5240);
    }
    if (0x5260..=0x527F).contains(&kc) {
        return format!("Toggle layer {}", kc - 0x5260);
    }
    if (0x5280..=0x529F).contains(&kc) {
        return format!("One-shot layer {}", kc - 0x5280);
    }
    if (0x7700..=0x770F).contains(&kc) {
        return format!("Macro M{}", kc - 0x7700 + 1);
    }
    if let Some((_, title)) = extra_rgb_info(kc) {
        return title.to_string();
    }
    if let Some(sk) = RGB_KEYS
        .iter()
        .chain(SIDE_KEYS.iter())
        .chain(EXPAND_KEYS.iter())
        .chain(SYSTEM_KEYS.iter())
        .find(|x| x.keycode == kc)
    {
        return sk.title.to_string();
    }
    match kc {
        0x2A => "Backspace".into(),
        0x32 => "ISO # / ~ (beside Enter)".into(),
        0x39 => "Caps Lock".into(),
        0x46 => "Print Screen".into(),
        0x47 => "Scroll Lock".into(),
        0x49 => "Insert".into(),
        0x4B => "Page Up".into(),
        0x4C => "Delete".into(),
        0x4E => "Page Down".into(),
        0x4F => "Right Arrow".into(),
        0x50 => "Left Arrow".into(),
        0x51 => "Down Arrow".into(),
        0x52 => "Up Arrow".into(),
        0x53 => "Num Lock".into(),
        0x64 => "ISO \\ / | (beside Left Shift)".into(),
        0x65 => "Menu / App".into(),
        0xE0 => "Left Ctrl".into(),
        0xE1 => "Left Shift".into(),
        0xE2 => "Left Alt".into(),
        0xE3 => "Left Win".into(),
        0xE4 => "Right Ctrl".into(),
        0xE5 => "Right Shift".into(),
        0xE6 => "Right Alt".into(),
        0xE7 => "Right Win".into(),
        _ => basic_name(kc)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{kc:#06x}")),
    }
}

pub fn cap_legend(kc: u16) -> String {
    dual_legend(kc)
        .map(|s| s.to_string())
        .unwrap_or_else(|| kc_name(kc))
}

pub fn parse_key(input: &str) -> Option<u16> {
    if input == " " {
        return Some(0x2C);
    }
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u16::from_str_radix(hex, 16).ok();
    }
    let lower = s.to_ascii_lowercase();
    // Single-character main keys first so "1" is the main 1 key (0x1E), not keycode 1 or keypad 1.
    if lower.len() == 1 {
        let ch = lower.chars().next()?;
        if ch.is_ascii_lowercase() {
            return Some(0x04 + (ch as u16 - b'a' as u16));
        }
        if ('1'..='9').contains(&ch) {
            return Some(0x1E + (ch as u16 - b'1' as u16));
        }
        if ch == '0' {
            return Some(0x27);
        }
    }
    match lower.as_str() {
        // Main keys take precedence over keypad keys.
        "none" | "xxxx" => Some(0x0000),
        "trans" | "----" => Some(0x0001),
        "enter" | "return" => Some(0x28),
        "esc" | "escape" => Some(0x29),
        "backspace" | "bspc" | "back space" | "back" => Some(0x2A),
        "tab" => Some(0x2B),
        "space" => Some(0x2C),
        "-" => Some(0x2D),
        "=" => Some(0x2E),
        "[" => Some(0x2F),
        "]" => Some(0x30),
        "\\" => Some(0x31),
        "iso #" | "iso#" | "#" => Some(0x32),
        ";" => Some(0x33),
        "'" => Some(0x34),
        "`" => Some(0x35),
        "," => Some(0x36),
        "." => Some(0x37),
        "/" => Some(0x38),
        "caps" | "capslock" | "caps lock" => Some(0x39),
        "f1" => Some(0x3A),
        "f2" => Some(0x3B),
        "f3" => Some(0x3C),
        "f4" => Some(0x3D),
        "f5" => Some(0x3E),
        "f6" => Some(0x3F),
        "f7" => Some(0x40),
        "f8" => Some(0x41),
        "f9" => Some(0x42),
        "f10" => Some(0x43),
        "f11" => Some(0x44),
        "f12" => Some(0x45),
        "print screen" | "prtsc" | "printscreen" => Some(0x46),
        "scroll lock" | "scrlk" | "scrolllock" => Some(0x47),
        "pause" => Some(0x48),
        "insert" | "ins" => Some(0x49),
        "home" => Some(0x4A),
        "page up" | "pgup" | "pageup" => Some(0x4B),
        "delete" | "del" => Some(0x4C),
        "end" => Some(0x4D),
        "page down" | "pgdn" | "pagedown" => Some(0x4E),
        "right" | "arrowright" | "rgt" | "->" => Some(0x4F),
        "left" | "arrowleft" | "lft" | "<-" => Some(0x50),
        "down" | "arrowdown" | "dn" => Some(0x51),
        "up" | "arrowup" => Some(0x52),
        "num lock" | "numlock" | "numlk" => Some(0x53),
        "num /" | "kp/" => Some(0x54),
        "num *" | "kp*" => Some(0x55),
        "num -" | "kp-" => Some(0x56),
        "num +" | "kp+" => Some(0x57),
        "num enter" | "kpent" | "kp enter" => Some(0x58),
        "num 1" | "kp1" => Some(0x59),
        "num 2" | "kp2" => Some(0x5A),
        "num 3" | "kp3" => Some(0x5B),
        "num 4" | "kp4" => Some(0x5C),
        "num 5" | "kp5" => Some(0x5D),
        "num 6" | "kp6" => Some(0x5E),
        "num 7" | "kp7" => Some(0x5F),
        "num 8" | "kp8" => Some(0x60),
        "num 9" | "kp9" => Some(0x61),
        "num 0" | "kp0" => Some(0x62),
        "num ." | "kp." => Some(0x63),
        "iso \\" | "iso\\" => Some(0x64),
        "menu" | "app" => Some(0x65),
        "f13" => Some(0x68),
        "f14" => Some(0x69),
        "f15" => Some(0x6A),
        "f16" => Some(0x6B),
        "f17" => Some(0x6C),
        "f18" => Some(0x6D),
        "f19" => Some(0x6E),
        "f20" => Some(0x6F),
        "f21" => Some(0x70),
        "f22" => Some(0x71),
        "f23" => Some(0x72),
        "f24" => Some(0x73),
        "pwr" | "power" => Some(0xA5),
        "sleep" => Some(0xA6),
        "wake" => Some(0xA7),
        "mute" => Some(0xA8),
        "vol+" | "volup" => Some(0xA9),
        "vol-" | "voldn" | "voldown" => Some(0xAA),
        "next" => Some(0xAB),
        "prev" => Some(0xAC),
        "mstop" => Some(0xAD),
        "play" => Some(0xAE),
        "media" => Some(0xAF),
        "eject" => Some(0xB0),
        "mail" => Some(0xB1),
        "calc" => Some(0xB2),
        "mypc" => Some(0xB3),
        "find" => Some(0xB4),
        "whome" => Some(0xB5),
        "wback" => Some(0xB6),
        "wfwd" | "fwd" => Some(0xB7),
        "wstop" | "stop" => Some(0xB8),
        "wrefr" | "refr" => Some(0xB9),
        "wfav" | "fav" => Some(0xBA),
        "ff" => Some(0xBB),
        "rew" => Some(0xBC),
        "scrbr+" => Some(0xBD),
        "scrbr-" => Some(0xBE),
        "mctl" => Some(0xC1),
        "lpad" => Some(0xC2),
        "msup" => Some(0xCD),
        "msdn" => Some(0xCE),
        "mslt" => Some(0xCF),
        "msrt" => Some(0xD0),
        "btn1" => Some(0xD1),
        "btn2" => Some(0xD2),
        "btn3" => Some(0xD3),
        "btn4" => Some(0xD4),
        "btn5" => Some(0xD5),
        "btn6" => Some(0xD6),
        "btn7" => Some(0xD7),
        "btn8" => Some(0xD8),
        "whup" => Some(0xD9),
        "whdn" => Some(0xDA),
        "whlt" => Some(0xDB),
        "whrt" => Some(0xDC),
        "left ctrl" | "lctl" | "ctrl" | "control" => Some(0xE0),
        "left shift" | "lsft" | "shift" => Some(0xE1),
        "left alt" | "lalt" | "alt" => Some(0xE2),
        "left win" | "lwin" | "lgui" | "win" | "meta" | "super" => Some(0xE3),
        "right ctrl" | "rctl" => Some(0xE4),
        "right shift" | "rsft" => Some(0xE5),
        "right alt" | "ralt" => Some(0xE6),
        "right win" | "rwin" | "rgui" => Some(0xE7),
        "sat+" => Some(0x7825),
        "sat-" => Some(0x7826),
        other => {
            if let Some(sk) = RGB_KEYS
                .iter()
                .chain(SIDE_KEYS.iter())
                .chain(EXPAND_KEYS.iter())
                .find(|x| x.short.eq_ignore_ascii_case(other))
            {
                return Some(sk.keycode);
            }
            if let Some(rest) = other.strip_prefix('m') {
                if let Ok(n) = rest.parse::<u16>() {
                    if (1..=16).contains(&n) {
                        return Some(0x7700 + n - 1);
                    }
                }
            }
            if let Some(rest) = other.strip_prefix("fn") {
                if let Ok(n) = rest.parse::<u16>() {
                    if n <= 0x1F {
                        return Some(0x5220 + n);
                    }
                }
            }
            for &(prefix, base) in &[
                ("to(", 0x5200u16),
                ("mo(", 0x5220),
                ("df(", 0x5240),
                ("tg(", 0x5260),
                ("osl(", 0x5280),
            ] {
                if let Some(inner) = other.strip_prefix(prefix).and_then(|t| t.strip_suffix(')')) {
                    if let Ok(n) = inner.parse::<u16>() {
                        if n <= 0x1F {
                            return Some(base + n);
                        }
                    }
                }
            }
            s.parse::<u16>().ok()
        }
    }
}
