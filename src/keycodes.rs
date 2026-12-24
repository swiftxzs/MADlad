pub fn basic_name(kc: u16) -> Option<&'static str> {
    match kc {
        0x00 => Some("----"),
        0x01 => Some("XXXX"),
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
        0x32 => Some("#"),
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
        0x54 => Some("KP/"),
        0x55 => Some("KP*"),
        0x56 => Some("KP-"),
        0x57 => Some("KP+"),
        0x58 => Some("KPEnt"),
        0x59 => Some("KP1"),
        0x5A => Some("KP2"),
        0x5B => Some("KP3"),
        0x5C => Some("KP4"),
        0x5D => Some("KP5"),
        0x5E => Some("KP6"),
        0x5F => Some("KP7"),
        0x60 => Some("KP8"),
        0x61 => Some("KP9"),
        0x62 => Some("KP0"),
        0x63 => Some("KP."),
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
        short: "Home",
        title: "Browser Home",
        keycode: 0xB5,
    },
    SpecialKey {
        short: "Back",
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
        short: "Bri+",
        title: "Brightness +",
        keycode: 0xBD,
    },
    SpecialKey {
        short: "Bri-",
        title: "Brightness -",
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

pub const RGB_KEYS: &[SpecialKey] = &[
    SpecialKey {
        short: "RGB",
        title: "Turn RGB Lighting On or Off",
        keycode: 0x7800,
    },
    SpecialKey {
        short: "Mod+",
        title: "Next RGB Mode",
        keycode: 0x7801,
    },
    SpecialKey {
        short: "Mod-",
        title: "Previous RGB Mode",
        keycode: 0x7802,
    },
    SpecialKey {
        short: "Hue+",
        title: "Increase Color Hue",
        keycode: 0x7803,
    },
    SpecialKey {
        short: "Hue-",
        title: "Decrease Hue",
        keycode: 0x7804,
    },
    SpecialKey {
        short: "Bri+",
        title: "Increase Brightness",
        keycode: 0x7807,
    },
    SpecialKey {
        short: "Bri-",
        title: "Decrease Brightness",
        keycode: 0x7808,
    },
    SpecialKey {
        short: "Spd+",
        title: "Increase RGB effect speed",
        keycode: 0x7809,
    },
    SpecialKey {
        short: "Spd-",
        title: "Decrease the RGB effect speed",
        keycode: 0x780A,
    },
];

pub fn kc_name(kc: u16) -> String {
    if (0x5220..=0x523F).contains(&kc) {
        return format!("Fn{}", kc - 0x5220);
    }
    if (0x7700..=0x770F).contains(&kc) {
        return format!("M{}", kc - 0x7700 + 1);
    }
    if let Some(r) = RGB_KEYS.iter().find(|x| x.keycode == kc) {
        return r.short.to_string();
    }
    if let Some(s) = SYSTEM_KEYS.iter().find(|x| x.keycode == kc) {
        return s.short.to_string();
    }
    match kc {
        0x00 | 0x01 => String::new(),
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
    if s.chars().all(|c| c.is_ascii_digit()) && s.len() > 1 {
        return s.parse::<u16>().ok();
    }
    let lower = s.to_ascii_lowercase();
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
        "enter" | "return" => Some(0x28),
        "esc" | "escape" => Some(0x29),
        "backspace" | "bspc" | "back space" => Some(0x2A),
        "tab" => Some(0x2B),
        "space" => Some(0x2C),
        "-" => Some(0x2D),
        "=" => Some(0x2E),
        "[" => Some(0x2F),
        "]" => Some(0x30),
        "\\" => Some(0x31),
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
        "right" | "arrowright" => Some(0x4F),
        "left" | "arrowleft" => Some(0x50),
        "down" | "arrowdown" => Some(0x51),
        "up" | "arrowup" => Some(0x52),
        "menu" | "app" => Some(0x65),
        "left ctrl" | "lctl" | "ctrl" | "control" => Some(0xE0),
        "left shift" | "lsft" | "shift" => Some(0xE1),
        "left alt" | "lalt" | "alt" => Some(0xE2),
        "left win" | "lgui" | "win" | "meta" | "super" => Some(0xE3),
        "right ctrl" | "rctl" => Some(0xE4),
        "right shift" | "rsft" => Some(0xE5),
        "right alt" | "ralt" => Some(0xE6),
        "right win" | "rgui" => Some(0xE7),
        _ => s.parse::<u16>().ok(),
    }
}
