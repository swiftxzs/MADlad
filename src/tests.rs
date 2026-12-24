//! Checks of the logic that needs no keyboard attached.

use crate::features::{decode_macro, encode_macro, split_macro_buffer, MacroStep};
use crate::profile::{
    default_profile, key_str, safe_profile_name, PerformanceSettings, Profile, RapidTriggerSpec,
};
use crate::settings::AppSettings;
use crate::switcher::{ForegroundApp, Rule, SwitcherConfig};
use crate::ui::state::TravelGaugeState;

#[test]
fn rapid_trigger_resets_and_retriggers_by_distance() {
    let mut g = TravelGaugeState::default();
    let mut step = |mm| g.step(mm, 1.5, true, 0.5, 0.3);
    assert!(!step(1.4), "above the actuation point");
    assert!(step(1.5), "actuates");
    assert!(step(2.5), "stays down going deeper");
    assert!(step(2.3), "0.2 up is less than the release distance");
    assert!(!step(2.1), "0.4 up releases");
    assert!(!step(2.4), "0.3 down is less than the press distance");
    assert!(step(2.7), "0.6 down triggers again");
    assert!(!step(0.5), "back at the top");
}

#[test]
fn without_rapid_trigger_only_the_actuation_point_counts() {
    let mut g = TravelGaugeState::default();
    assert!(g.step(2.0, 1.5, false, 0.5, 0.5));
    assert!(g.step(1.5, 1.5, false, 0.5, 0.5));
    assert!(!g.step(1.49, 1.5, false, 0.5, 0.5));
}

#[test]
fn per_key_overrides_survive_a_save_and_load() {
    let dir = std::env::temp_dir().join(format!("madlad-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("T.json");

    let mut p = default_profile("T");
    p.actuation.overrides_mm.insert(key_str(1, 2), 0.8);
    p.rapid_trigger.overrides.insert(
        key_str(1, 2),
        RapidTriggerSpec {
            enabled: true,
            press_mm: 0.15,
            release_mm: 0.2,
        },
    );
    p.save(&path).unwrap();
    let back = Profile::load(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(back.actuation_for(1, 2), 0.8);
    assert_eq!(back.actuation_for(0, 0), back.actuation.default_mm);
    let rt = back.rapid_trigger_for(1, 2);
    assert!(rt.enabled);
    assert_eq!((rt.press_mm, rt.release_mm), (0.15, 0.2));
}

#[test]
fn profile_names_cannot_leave_the_profile_folder() {
    assert!(safe_profile_name("FPS Pro").is_ok());
    for bad in ["", "..", "a/b", "a\\b", "c:evil"] {
        assert!(safe_profile_name(bad).is_err(), "{bad:?} accepted");
    }
}

#[test]
fn macros_encode_and_decode_to_the_same_steps() {
    let step = |kind: &str, text: &str, keycode, delay_ms| MacroStep {
        kind: kind.into(),
        text: text.into(),
        keycode,
        delay_ms,
    };
    let steps = vec![
        step("text", "gg", 0, 0),
        step("delay", "", 0, 250),
        step("down", "", 0xE1, 0),
        step("tap", "", 0x04, 0),
        step("up", "", 0xE1, 0),
    ];
    let bytes = encode_macro(&steps).unwrap();
    let back = decode_macro(&bytes);
    assert_eq!(encode_macro(&back).unwrap(), bytes);
    assert_eq!(back.len(), steps.len());

    let mut buffer = bytes.clone();
    buffer.push(0);
    buffer.push(0);
    let slots = split_macro_buffer(&buffer, 2);
    assert_eq!(slots[0], bytes);
    assert!(slots[1].is_empty());
}

#[test]
fn auto_switch_picks_the_rule_then_the_default() {
    let mut cfg: SwitcherConfig = serde_json::from_str("{}").unwrap();
    cfg.default_profile = "Typing".into();
    cfg.rules = vec![Rule {
        profile: "FPS".into(),
        exe: Some("cs2.exe".into()),
        title_contains: None,
    }];
    let app = |exe: &str| ForegroundApp {
        exe: exe.into(),
        path: String::new(),
        title: String::new(),
    };
    assert_eq!(cfg.resolve(Some(&app("CS2.exe"))).as_deref(), Some("FPS"));
    assert_eq!(
        cfg.resolve(Some(&app("notepad.exe"))).as_deref(),
        Some("Typing")
    );
    assert_eq!(cfg.resolve(None).as_deref(), Some("Typing"));
}

#[test]
fn settings_a_profile_does_not_mention_stay_unset() {
    let p: PerformanceSettings = serde_json::from_str(r#"{"dead_band_top":0.2}"#).unwrap();
    assert_eq!(
        (p.nkro_switch, p.game_mode, p.bottom_optimize),
        (None, None, None)
    );
    assert_eq!(
        serde_json::to_value(&p).unwrap().as_object().unwrap().len(),
        1
    );
}

#[test]
fn settings_from_before_the_lighting_option_still_load() {
    let s: AppSettings =
        serde_json::from_str(r#"{"check_updates":false,"start_at_login":true}"#).unwrap();
    assert!(s.start_at_login && !s.hide_lighting);
}

#[test]
fn closing_the_window_quits_unless_the_tray_is_chosen() {
    let old: AppSettings = serde_json::from_str(r#"{"start_at_login":true}"#).unwrap();
    assert!(!old.close_to_tray, "an existing install must quit on close");
    let on: AppSettings = serde_json::from_str(r#"{"close_to_tray":true}"#).unwrap();
    assert!(on.close_to_tray);
}

#[test]
fn profile_names_reject_windows_reserved_device_names() {
    for bad in [
        "CON", "con", "PRN", "AUX", "NUL", "COM1", "com9", "LPT1", "lpt9",
    ] {
        assert!(
            safe_profile_name(bad).is_err(),
            "{bad:?} should be rejected"
        );
    }
}

#[test]
fn macro_delay_clamp_never_emits_nul_terminator() {
    let steps = vec![
        MacroStep::delay(u32::MAX),
        MacroStep::delay(65025),
        MacroStep::delay(65024),
    ];
    let bytes = encode_macro(&steps).unwrap();
    assert!(
        !bytes.contains(&0x00),
        "encoded delay must never contain 0x00"
    );
    let back = decode_macro(&bytes);
    assert_eq!(back.len(), 3);
    assert_eq!(back[0].delay_ms, 65024);
    assert_eq!(back[1].delay_ms, 65024);
    assert_eq!(back[2].delay_ms, 65024);
}

#[test]
fn macro_encoder_rejects_nul_keycodes_and_decoder_stops_on_truncated_escape() {
    assert!(encode_macro(&[MacroStep::key("tap", 0x0000)]).is_err());
    assert!(encode_macro(&[MacroStep::key("tap", 0x5200)]).is_err());
    assert!(encode_macro(&[MacroStep::key("down", 0x7800)]).is_err());

    // Truncated extended tap [0x01, 0x05, 0x04] must not turn 0x04 into text.
    let decoded = decode_macro(&[0x01, 0x05, 0x04]);
    assert!(decoded.is_empty());
}

#[test]
fn check_packet_policy_enforces_write_and_verification_gates() {
    use crate::device::Mad68;
    use crate::protocol::{Cmd, Vendor, CUSTOM_CHANNEL, REPORT_SIZE};

    // Unhandled (0xFF) is refused.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::Unhandled as u8;
    assert!(
        Mad68::check_packet_policy(&pkt, true, true, true, true, true, Some(12), "test").is_err()
    );

    // Unknown vendor sub-command on CUSTOM_CHANNEL is refused.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::GetKeyboardValue as u8;
    pkt[1] = CUSTOM_CHANNEL;
    pkt[2] = 0xFE;
    assert!(
        Mad68::check_packet_policy(&pkt, true, true, true, true, true, Some(12), "test").is_err()
    );

    // VialPrefix + TapDanceSet must obey the unverified board/firmware lock.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::VialPrefix as u8;
    pkt[1] = Vendor::ENTRY_OP;
    pkt[2] = Vendor::TapDanceSet as u8;
    assert!(
        Mad68::check_packet_policy(&pkt, true, false, false, true, false, Some(12), "test")
            .is_err()
    );
    assert!(
        Mad68::check_packet_policy(&pkt, true, false, false, false, true, Some(99), "test")
            .is_err()
    );
    assert!(
        Mad68::check_packet_policy(&pkt, true, false, false, true, true, Some(12), "test").is_ok()
    );
    assert!(
        Mad68::check_packet_policy(&pkt, false, false, true, true, true, Some(12), "test").is_err()
    );

    // Unknown VialPrefix sub-command is refused.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::VialPrefix as u8;
    pkt[1] = 0x99;
    assert!(
        Mad68::check_packet_policy(&pkt, true, true, true, true, true, Some(12), "test").is_err()
    );
}

#[test]
fn parse_key_handles_literal_space_and_colour_effects_includes_customization() {
    assert_eq!(crate::keycodes::parse_key(" "), Some(0x2C));
    assert_eq!(crate::keycodes::parse_key("space"), Some(0x2C));
    assert!(crate::protocol::COLOUR_EFFECTS.contains(&1));
}

/// In-memory mock keyboard implementing `HidTransport` so protocol, profile, and
/// backup/restore logic can be verified end-to-end without hardware attached.
struct MockKeyboard {
    state: std::sync::Mutex<MockState>,
}

struct MockState {
    rows: usize,
    cols: usize,
    keymap: Vec<u8>,
    macros: Vec<u8>,
    actuation: Vec<f32>,
    rt: Vec<(bool, f32, f32)>,
    calibration: Vec<u8>,
    colors: Vec<[u8; 3]>,
    light: crate::features::LightInfo,
    dead_band: crate::features::DeadBand,
    feature: crate::features::KeyboardFeature,
    game_mode: u8,
    bottom_optimize: u8,
    advanced_keys: Vec<crate::features::AdvancedKey>,
    sent_flash_ops: Vec<(u8, u8)>,
    actuation_read_packets: usize,
    rt_read_packets: usize,
    keymap_read_packets: usize,
    save_lighting_calls: usize,
    pending_reply: Option<[u8; crate::protocol::REPORT_SIZE]>,
}

impl MockKeyboard {
    fn new(rows: usize, cols: usize) -> Self {
        let total = rows * cols;
        Self {
            state: std::sync::Mutex::new(MockState {
                rows,
                cols,
                keymap: vec![0x00; 4 * total * 2],
                macros: vec![0x00; 64],
                actuation: vec![1.5; total],
                rt: vec![(false, 0.5, 0.5); total],
                calibration: vec![0u8; total],
                colors: vec![[255, 255, 255]; total],
                light: crate::features::LightInfo {
                    effect: 2,
                    speed: 128,
                    r: 255,
                    g: 0,
                    b: 0,
                    brightness: 180,
                },
                dead_band: crate::features::DeadBand {
                    top_mm: 0.1,
                    bottom_mm: 0.1,
                },
                feature: crate::features::KeyboardFeature::default(),
                game_mode: 0,
                bottom_optimize: 0,
                advanced_keys: (0..16)
                    .map(|i| crate::features::AdvancedKey::empty(i as u8))
                    .collect(),
                sent_flash_ops: Vec::new(),
                actuation_read_packets: 0,
                rt_read_packets: 0,
                keymap_read_packets: 0,
                save_lighting_calls: 0,
                pending_reply: None,
            }),
        }
    }
}

impl crate::device::HidTransport for MockKeyboard {
    fn write_report(&self, data: &[u8]) -> Result<usize, String> {
        use crate::protocol::{
            travel_bytes, travel_from_bytes, AdvancedKeyMode, Cmd, SubField, Vendor,
            BULK_FLASH_OP_AT, BULK_OFFSET_AT, BULK_READ_DATA_AT, BULK_SIZE_AT, BULK_WRITE_DATA_AT,
            CUSTOM_CHANNEL, KNOWN_PROTOCOL_VERSION, REPORT_SIZE,
        };
        let pkt = &data[1..1 + REPORT_SIZE];
        let mut st = self.state.lock().unwrap();
        let mut reply = [0u8; REPORT_SIZE];
        reply[0] = pkt[0];
        match Cmd::from_u8(pkt[0]) {
            Some(Cmd::GetProtocolVersion) => {
                let [hi, lo] = KNOWN_PROTOCOL_VERSION.to_be_bytes();
                reply[1] = hi;
                reply[2] = lo;
            }
            Some(Cmd::DynamicKeymapMacroGetCount) => {
                reply[1] = 16;
            }
            Some(Cmd::DynamicKeymapMacroGetBufferSize) => {
                let [hi, lo] = (st.macros.len() as u16).to_be_bytes();
                reply[1] = hi;
                reply[2] = lo;
            }
            Some(Cmd::DynamicKeymapGetBuffer) => {
                st.keymap_read_packets += 1;
                let off = u16::from_be_bytes([pkt[1], pkt[2]]) as usize;
                let sz = pkt[3] as usize;
                reply[1..4].copy_from_slice(&pkt[1..4]);
                let end = (off + sz).min(st.keymap.len());
                if off < end {
                    reply[4..4 + (end - off)].copy_from_slice(&st.keymap[off..end]);
                }
            }
            Some(Cmd::DynamicKeymapSetKeycode) => {
                let layer = pkt[1] as usize;
                let row = pkt[2] as usize;
                let col = pkt[3] as usize;
                let off = ((layer * st.rows + row) * st.cols + col) * 2;
                if off + 1 < st.keymap.len() {
                    st.keymap[off] = pkt[4];
                    st.keymap[off + 1] = pkt[5];
                }
            }
            Some(Cmd::DynamicKeymapMacroGetBuffer) => {
                let off = u16::from_be_bytes([pkt[1], pkt[2]]) as usize;
                let sz = pkt[3] as usize;
                reply[1..4].copy_from_slice(&pkt[1..4]);
                let end = (off + sz).min(st.macros.len());
                if off < end {
                    reply[4..4 + (end - off)].copy_from_slice(&st.macros[off..end]);
                }
            }
            Some(Cmd::CustomGetValue) => {
                reply[1] = pkt[1];
                if pkt[1] == Vendor::LightInfo as u8 {
                    reply[2] = st.light.effect;
                    reply[4] = st.light.speed;
                    reply[5] = st.light.r;
                    reply[6] = st.light.g;
                    reply[7] = st.light.b;
                    reply[8] = st.light.brightness;
                } else if pkt[1] == Vendor::GetCustomLamplight as u8 {
                    let count = pkt[4] as usize;
                    for i in 0..count {
                        let c = st.colors.get(i).copied().unwrap_or([0, 0, 0]);
                        reply[5 + i * 3..5 + i * 3 + 3].copy_from_slice(&c);
                    }
                }
            }
            Some(Cmd::GetKeyboardValue) if pkt[1] == CUSTOM_CHANNEL => {
                reply[1] = CUSTOM_CHANNEL;
                reply[2] = pkt[2];
                match Vendor::from_u8(pkt[2]) {
                    Some(Vendor::BufferTogTh) => {
                        st.actuation_read_packets += 1;
                        let off = u16::from_be_bytes([pkt[BULK_OFFSET_AT], pkt[BULK_OFFSET_AT + 1]])
                            as usize;
                        let count = pkt[BULK_SIZE_AT] as usize;
                        for i in 0..count {
                            let mm = st.actuation.get(off + i).copied().unwrap_or(1.5);
                            let tb = travel_bytes(mm);
                            reply[BULK_READ_DATA_AT + i * 2..BULK_READ_DATA_AT + i * 2 + 2]
                                .copy_from_slice(&tb);
                        }
                    }
                    Some(Vendor::BufferRt) => {
                        st.rt_read_packets += 1;
                        let off = u16::from_be_bytes([pkt[BULK_OFFSET_AT], pkt[BULK_OFFSET_AT + 1]])
                            as usize;
                        let count = pkt[BULK_SIZE_AT] as usize;
                        for i in 0..count {
                            let (en, rel, prs) =
                                st.rt.get(off + i).copied().unwrap_or((false, 0.5, 0.5));
                            let b = BULK_READ_DATA_AT + i * 5;
                            reply[b] = if en { 1 } else { 0 };
                            reply[b + 1..b + 3].copy_from_slice(&travel_bytes(rel));
                            reply[b + 3..b + 5].copy_from_slice(&travel_bytes(prs));
                        }
                    }
                    Some(Vendor::Calibration) => {
                        let off = u16::from_be_bytes([pkt[BULK_OFFSET_AT], pkt[BULK_OFFSET_AT + 1]])
                            as usize;
                        let count = pkt[BULK_SIZE_AT] as usize;
                        for i in 0..count {
                            reply[BULK_READ_DATA_AT + i] =
                                st.calibration.get(off + i).copied().unwrap_or(0);
                        }
                    }
                    Some(Vendor::DeadBand) => {
                        let t = travel_bytes(st.dead_band.top_mm);
                        let b = travel_bytes(st.dead_band.bottom_mm);
                        reply[3] = t[0];
                        reply[4] = t[1];
                        reply[5] = b[0];
                        reply[6] = b[1];
                    }
                    Some(Vendor::Feature) => {
                        reply[3] = st.feature.rgb_area;
                        reply[4] = st.feature.wasd_switch;
                        reply[5] = st.feature.mac_switch;
                        reply[6] = st.feature.win_lock;
                        reply[7] = st.feature.nkro_switch;
                    }
                    Some(Vendor::GameMode) => reply[3] = st.game_mode,
                    Some(Vendor::BottomOptimizeSwitch) => reply[3] = st.bottom_optimize,
                    Some(Vendor::Rs) => {
                        let idx = pkt[6] as usize;
                        if let Some(ak) = st.advanced_keys.get(idx) {
                            reply[6] = ak.index;
                            reply[7] = ak.mode_enum() as u8;
                            reply[8] = ak.id;
                            let [hi, lo] = ak.rs_apc_lv.to_be_bytes();
                            reply[9] = hi;
                            reply[10] = lo;
                            reply[11] = ak.gapc_sw;
                            reply[12] = ak.rt_sw;
                            reply[13] = ak.key1_row;
                            reply[14] = ak.key1_col;
                            reply[15] = ak.key2_row;
                            reply[16] = ak.key2_col;
                            reply[17] = ak.layer;
                        }
                    }
                    _ => {}
                }
            }
            Some(Cmd::SetKeyboardValue) if pkt[1] == CUSTOM_CHANNEL => {
                reply[1] = CUSTOM_CHANNEL;
                reply[2] = pkt[2];
                match Vendor::from_u8(pkt[2]) {
                    Some(Vendor::OneTogTh) => {
                        let row = pkt[3] as usize;
                        let col = pkt[4] as usize;
                        let mm = travel_from_bytes(&pkt[5..7]);
                        let idx = row * st.cols + col;
                        if idx < st.actuation.len() {
                            st.actuation[idx] = mm;
                        }
                    }
                    Some(Vendor::BufferTogTh) => {
                        st.sent_flash_ops.push((pkt[2], pkt[BULK_FLASH_OP_AT]));
                        let off = u16::from_be_bytes([pkt[BULK_OFFSET_AT], pkt[BULK_OFFSET_AT + 1]])
                            as usize;
                        let count = pkt[BULK_SIZE_AT] as usize;
                        for i in 0..count {
                            let mm = travel_from_bytes(
                                &pkt[BULK_WRITE_DATA_AT + i * 2..BULK_WRITE_DATA_AT + i * 2 + 2],
                            );
                            if off + i < st.actuation.len() {
                                st.actuation[off + i] = mm;
                            }
                        }
                    }
                    Some(Vendor::BufferRt) => {
                        st.sent_flash_ops.push((pkt[2], pkt[BULK_FLASH_OP_AT]));
                        let off = u16::from_be_bytes([pkt[BULK_OFFSET_AT], pkt[BULK_OFFSET_AT + 1]])
                            as usize;
                        let count = pkt[BULK_SIZE_AT] as usize;
                        for i in 0..count {
                            let b = BULK_WRITE_DATA_AT + i * 5;
                            let en = pkt[b] != 0;
                            let rel = travel_from_bytes(&pkt[b + 1..b + 3]);
                            let prs = travel_from_bytes(&pkt[b + 3..b + 5]);
                            if off + i < st.rt.len() {
                                st.rt[off + i] = (en, rel, prs);
                            }
                        }
                    }
                    Some(Vendor::Rs) if pkt[5] == SubField::Set as u8 => {
                        let idx = pkt[6] as usize;
                        let mode =
                            AdvancedKeyMode::from_u8(pkt[7]).unwrap_or(AdvancedKeyMode::None);
                        let ak = crate::features::AdvancedKey {
                            index: idx as u8,
                            mode: mode.as_str().to_string(),
                            id: pkt[8],
                            rs_apc_lv: u16::from_be_bytes([pkt[9], pkt[10]]),
                            gapc_sw: pkt[11],
                            rt_sw: pkt[12],
                            key1_row: pkt[13],
                            key1_col: pkt[14],
                            key2_row: pkt[15],
                            key2_col: pkt[16],
                            layer: pkt[17],
                        };
                        if idx < st.advanced_keys.len() {
                            st.advanced_keys[idx] = ak.clone();
                        }
                        // Simulate firmware bug: writing an advanced key resets actuation on
                        // its bound keys to 2.00 mm until actuation is re-written.
                        let cols = st.cols;
                        for (r, c) in [(ak.key1_row, ak.key1_col), (ak.key2_row, ak.key2_col)] {
                            let k = (r as usize) * cols + (c as usize);
                            if k < st.actuation.len() {
                                st.actuation[k] = 2.0;
                            }
                        }
                    }
                    Some(Vendor::SaveLamplight) => {
                        st.save_lighting_calls += 1;
                    }
                    _ => {}
                }
            }
            Some(Cmd::CustomSetValue) => {
                reply[1] = pkt[1];
            }
            _ => {}
        }
        st.pending_reply = Some(reply);
        Ok(data.len())
    }

    fn read_report(&self, buf: &mut [u8], _timeout_ms: i32) -> Result<usize, String> {
        let mut st = self.state.lock().unwrap();
        let reply = st.pending_reply.take().ok_or("no mock reply")?;
        buf[..reply.len()].copy_from_slice(&reply);
        Ok(reply.len())
    }
}

#[test]
fn vendor_flash_save_sequence_multi_single_and_partial_rejection() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::{default_board, BoardSpec};
    use crate::protocol::{FlashOp, Vendor};

    // Multi-chunk persist: Erase on chunk 0, Normal in middle, Write on final chunk.
    let spec = default_board();
    let total = spec.total_keys();
    let mock = std::sync::Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    let kb = Mad68::from_transport(
        Box::new(SharedMockTransport(std::sync::Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec,
    );

    // Partial persist must fail before sending anything.
    assert!(kb.write_actuation_bulk(&[1.5_f32; 5], 0, true).is_err());
    assert!(kb
        .write_actuation_bulk(&vec![1.5_f32; total - 1], 1, true)
        .is_err());
    assert!(mock.state.lock().unwrap().sent_flash_ops.is_empty());

    // Volatile write uses Normal on every chunk and allows partial ranges.
    let vol_packets = kb.write_actuation_bulk(&[1.5_f32; 5], 0, false).unwrap();
    assert_eq!(vol_packets, 1);
    assert_eq!(
        mock.state.lock().unwrap().sent_flash_ops,
        vec![(Vendor::BufferTogTh as u8, FlashOp::Normal as u8)]
    );
    mock.state.lock().unwrap().sent_flash_ops.clear();

    // Whole-table multi-chunk persist uses [Erase, Normal..., Write].
    let values = vec![1.5_f32; total];
    let packets = kb.write_actuation_bulk(&values, 0, true).unwrap();
    assert!(packets > 2, "75 keys should span >2 actuation chunks");
    let ops: Vec<u8> = mock
        .state
        .lock()
        .unwrap()
        .sent_flash_ops
        .iter()
        .map(|&(_, op)| op)
        .collect();
    assert_eq!(ops.len(), packets);
    assert_eq!(ops[0], FlashOp::Erase as u8);
    assert!(ops[1..ops.len() - 1]
        .iter()
        .all(|&op| op == FlashOp::Normal as u8));
    assert_eq!(*ops.last().unwrap(), FlashOp::Write as u8);

    // Single-chunk persist (small board whose whole table fits in 1 actuation chunk) uses EraseAndWrite.
    let tiny_spec = BoardSpec {
        product_id: 0x107D,
        name: "Tiny Test".into(),
        rows: 2,
        cols: 4,
        layers: 4,
        bootloader_id: 0,
        verified: true,
    };
    let tiny_mock = std::sync::Arc::new(MockKeyboard::new(tiny_spec.rows, tiny_spec.cols));
    let tiny_kb = Mad68::from_transport(
        Box::new(SharedMockTransport(std::sync::Arc::clone(&tiny_mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        tiny_spec,
    );
    let tiny_pkts = tiny_kb
        .write_actuation_bulk(&[1.5_f32; 8], 0, true)
        .unwrap();
    assert_eq!(tiny_pkts, 1);
    assert_eq!(
        tiny_mock.state.lock().unwrap().sent_flash_ops,
        vec![(Vendor::BufferTogTh as u8, FlashOp::EraseAndWrite as u8)]
    );
}

#[test]
fn apply_plan_persist_commits_full_live_rt_actuation_and_lighting_even_when_diff_empty() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;
    use crate::protocol::{FlashOp, Vendor};

    let spec = default_board();
    let mock = std::sync::Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(std::sync::Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec,
    );

    // Build a profile that already matches MockKeyboard's live RAM state.
    let mut prof = default_profile("Matching");
    prof.light = Some(mock.state.lock().unwrap().light.clone());
    prof.key_colors = None;
    prof.advanced_keys = None;
    prof.performance = None;

    let plan = prof.plan(&mut kb, false).unwrap();
    assert!(
        plan.is_empty(),
        "diff should be empty when device already matches in RAM"
    );

    // Executing with persist=true must still commit full actuation + RT + lighting to flash!
    plan.execute(&mut kb, true).unwrap();
    let st = mock.state.lock().unwrap();
    let act_ops: Vec<u8> = st
        .sent_flash_ops
        .iter()
        .filter(|&&(v, _)| v == Vendor::BufferTogTh as u8)
        .map(|&(_, op)| op)
        .collect();
    let rt_ops: Vec<u8> = st
        .sent_flash_ops
        .iter()
        .filter(|&&(v, _)| v == Vendor::BufferRt as u8)
        .map(|&(_, op)| op)
        .collect();
    assert_eq!(act_ops.first().copied(), Some(FlashOp::Erase as u8));
    assert_eq!(act_ops.last().copied(), Some(FlashOp::Write as u8));
    assert_eq!(rt_ops.first().copied(), Some(FlashOp::Erase as u8));
    assert_eq!(rt_ops.last().copied(), Some(FlashOp::Write as u8));
    assert_eq!(
        st.save_lighting_calls, 1,
        "persist=true must call save_lighting when profile has lighting"
    );
}

#[test]
fn apply_plan_temporary_only_strips_persistent_items() {
    use crate::features::{AdvancedKey, Dks, LightInfo, TapDance};
    use crate::profile::ApplyPlan;

    let plan = ApplyPlan {
        profile_name: "FPS".into(),
        actuation: Some(vec![0.4; 75]),
        rapid_trigger: Some(vec![]),
        keymap: Some(vec![0x04; 600]),
        actuation_changes: 5,
        rapid_trigger_changes: 2,
        key_colors: Some(vec![[255, 0, 0]; 75]),
        light: Some(LightInfo::default()),
        has_lighting: true,
        advanced_keys: vec![AdvancedKey::empty(0)],
        performance_patch: Some(PerformanceSettings {
            win_lock: Some(1),
            ..Default::default()
        }),
        tap_dance: vec![TapDance::empty(0)],
        dks: vec![Dks::empty(0)],
    };

    let tmp = plan.temporary_only();
    assert!(tmp.actuation.is_some());
    assert!(tmp.rapid_trigger.is_some());
    assert!(tmp.light.is_some());
    assert!(tmp.key_colors.is_some());
    assert!(tmp.keymap.is_none());
    assert!(tmp.advanced_keys.is_empty());
    assert!(tmp.tap_dance.is_empty());
    assert!(tmp.dks.is_empty());
    assert!(tmp.performance_patch.is_none());
}

#[test]
fn populated_mask_merges_partial_calibration_and_keymap_mask() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;

    let spec = default_board();
    let mock = std::sync::Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    {
        let mut st = mock.state.lock().unwrap();
        // Only slot 0 is calibrated.
        st.calibration[0] = 1;
        // Slot 5 has a keycode on layer 0, slot 10 has a keycode on layer 1.
        st.keymap[5 * 2 + 1] = 0x04; // A on layer 0
        let layer1_base = spec.total_keys() * 2;
        st.keymap[layer1_base + 10 * 2] = 0x78;
        st.keymap[layer1_base + 10 * 2 + 1] = 0x20;
    }

    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(std::sync::Arc::clone(&mock))),
        OpenOptions::default(),
        spec.clone(),
    );
    let mask = kb.populated_mask();
    assert!(kb.populated_known());
    assert!(mask[0], "calibrated slot must be populated");
    assert!(mask[5], "layer-0 keymap slot must be populated");
    assert!(mask[10], "layer-1 keymap slot must be populated");
    assert!(!mask[1], "uncalibrated and zero-keycode slot must be false");

    // When both calibration and keymap are all zeros, fall back to layout_mask with known=false.
    let empty_mock = MockKeyboard::new(spec.rows, spec.cols);
    let mut empty_kb = Mad68::from_transport(Box::new(empty_mock), OpenOptions::default(), spec);
    let fallback = empty_kb.populated_mask();
    assert!(!empty_kb.populated_known());
    assert_eq!(fallback.iter().filter(|&&b| b).count(), 68);
}

#[test]
fn fit_layout_handles_iso_extra_keys_and_falls_back_past_max_changes() {
    use crate::ui::keyboard::{build_layout, fit_layout, layout_mask, LAYOUT_65, MAX_FIT_CHANGES};

    // ISO 65%: ANSI 65% plus ISO # at (2, 12) and ISO \ at (3, 1).
    let mut iso_mask = layout_mask(5, 15);
    iso_mask[2 * 15 + 12] = true;
    iso_mask[3 * 15 + 1] = true;

    let (fitted, changes) = fit_layout(LAYOUT_65, &iso_mask, 15);
    assert_eq!(changes, 2);
    assert!(changes <= MAX_FIT_CHANGES);
    // Row 2: ISO # inserted at col 12 (1.0u), Enter at col 13 shrunk from 2.25u -> 1.25u.
    let iso_hash = fitted[2].iter().find(|k| k.col == 12).expect("ISO # cap");
    let enter = fitted[2].iter().find(|k| k.col == 13).expect("Enter cap");
    assert!((iso_hash.width_u - 1.0).abs() < 1e-4);
    assert!((enter.width_u - 1.25).abs() < 1e-4);
    // Row 3: LShift at col 0 shrunk from 2.25u -> 1.25u, ISO \ inserted at col 1 (1.0u).
    let lshift = fitted[3].iter().find(|k| k.col == 0).expect("LShift cap");
    let iso_bs = fitted[3].iter().find(|k| k.col == 1).expect("ISO \\ cap");
    assert!((lshift.width_u - 1.25).abs() < 1e-4);
    assert!((iso_bs.width_u - 1.0).abs() < 1e-4);

    let (built, guessed) = build_layout(5, 15, &iso_mask);
    assert!(!guessed, "ISO layout should fit without grid fallback");
    assert_eq!(built.iter().map(|r| r.len()).sum::<usize>(), 70);

    // > 6 differences must trigger grid fallback (guessed = true).
    let mut broken_mask = layout_mask(5, 15);
    for slot in broken_mask.iter_mut().take(10) {
        *slot = false;
    }
    let (_, changes_big) = fit_layout(LAYOUT_65, &broken_mask, 15);
    assert!(changes_big > MAX_FIT_CHANGES);
    let (grid, guessed_big) = build_layout(5, 15, &broken_mask);
    assert!(guessed_big);
    assert_eq!(grid.len(), 5);
    assert_eq!(grid[0].len(), 15);
}

#[test]
fn guess_cols_and_nano68_names() {
    use crate::devices::{describe, guess_cols, lookup};

    assert_eq!(guess_cols(Some("MAD60 HE")), 14);
    assert_eq!(guess_cols(Some("MAD63 HE")), 14);
    assert_eq!(guess_cols(Some("MAD65")), 15);
    assert_eq!(guess_cols(Some("MAD68R")), 15);
    assert_eq!(guess_cols(Some("MAD Smart")), 6);
    assert_eq!(guess_cols(Some("MAD_HE")), 15);
    assert_eq!(guess_cols(Some("MAD600")), 15);
    assert_eq!(guess_cols(None), 15);

    let unlisted = describe(0x1FFF, Some("MAD60 Custom"));
    assert_eq!(unlisted.cols, 14);
    assert!(!unlisted.verified);

    assert_eq!(lookup(0x10A3).unwrap().name, "NANO68");
    assert_eq!(lookup(0x10A4).unwrap().name, "NANO68 Pro");
}

#[test]
fn fix_legacy_rgb_rewrites_only_legacy_codes_and_parse_key_prefers_main_keys() {
    use crate::keycodes::{fix_legacy_rgb, is_legacy_rgb, kc_title, parse_key};

    // Mix of normal keys, legacy RGB codes (0x7800..=0x780A), already-good RGB (0x7820), and 0x7805 (unused).
    let input_kcs: &[u16] = &[0x0004, 0x7800, 0x7801, 0x7805, 0x780A, 0x7820, 0x7E01];
    let mut raw = Vec::new();
    for &kc in input_kcs {
        raw.extend_from_slice(&kc.to_be_bytes());
    }

    let (fixed, offsets) = fix_legacy_rgb(&raw);
    assert_eq!(offsets, vec![2, 4, 8]);
    let out_kcs: Vec<u16> = fixed
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_be_bytes(c))
        .collect();
    assert_eq!(
        out_kcs,
        vec![0x0004, 0x7820, 0x7821, 0x7805, 0x782A, 0x7820, 0x7E01]
    );
    assert!(is_legacy_rgb(0x7800));
    assert!(!is_legacy_rgb(0x7820));
    assert!(!kc_title(0x7820).is_empty());

    // Main keys take precedence over keypad keys.
    assert_eq!(parse_key("1"), Some(0x1E));
    assert_eq!(parse_key("Num 1"), Some(0x59));
    assert_eq!(parse_key("Enter"), Some(0x28));
    assert_eq!(parse_key("Num Enter"), Some(0x58));
    assert_eq!(parse_key("ISO #"), Some(0x32));
    assert_eq!(parse_key("ISO \\"), Some(0x64));
}

#[test]
fn profile_plan_detects_dead_band_and_rgb_changes() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;
    use crate::features::LightInfo;

    let spec = default_board();
    let mock = MockKeyboard::new(spec.rows, spec.cols);
    let mut kb = Mad68::from_transport(Box::new(mock), OpenOptions::default(), spec);

    let mut prof = default_profile("Test");
    // Same effect/speed/brightness as mock, different RGB (blue vs red).
    prof.light = Some(LightInfo {
        effect: 2,
        speed: 128,
        r: 0,
        g: 0,
        b: 255,
        brightness: 180,
    });
    // Only dead_band_top differs from mock (0.25 vs 0.1).
    prof.performance = Some(PerformanceSettings {
        dead_band_top: Some(0.25),
        ..Default::default()
    });
    let plan = prof.plan(&mut kb, false).unwrap();
    assert!(
        plan.light.is_some(),
        "RGB-only light change must be detected"
    );
    assert!(
        plan.performance_patch.is_some(),
        "dead_band-only change must be detected"
    );
}

#[test]
fn emergency_backup_round_trips_and_rejects_corrupted_sha256() {
    use crate::backup::{emergency_backup, plan_restore};
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;

    let spec = default_board();
    let mock = MockKeyboard::new(spec.rows, spec.cols);
    let kb = Mad68::from_transport(Box::new(mock), OpenOptions::default(), spec);

    let dir = std::env::temp_dir().join(format!("madlad-bk-test-{}", std::process::id()));
    let path = emergency_backup(&kb, &dir).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let changes = plan_restore(&kb, &json).unwrap();
    assert_eq!(
        changes.total(),
        0,
        "fresh emergency backup should match device"
    );

    // Corrupt keymap sha256 and ensure plan_restore rejects it.
    json["keymap"]["sha256"] = serde_json::Value::String("deadbeef".into());
    assert!(plan_restore(&kb, &json).is_err());
}

struct SharedMockTransport(std::sync::Arc<MockKeyboard>);

impl crate::device::HidTransport for SharedMockTransport {
    fn write_report(&self, data: &[u8]) -> Result<usize, String> {
        self.0.write_report(data)
    }
    fn read_report(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        self.0.read_report(buf, timeout_ms)
    }
}

#[test]
fn set_allow_unverified_toggles_writes_live_on_open_handle() {
    use crate::device::{Mad68, OpenOptions};

    let mut spec = crate::devices::default_board();
    spec.verified = false;
    let mock = MockKeyboard::new(spec.rows, spec.cols);
    let mut kb = Mad68::from_transport(
        Box::new(mock),
        OpenOptions {
            writes: true,
            allow_unverified: false,
            ..Default::default()
        },
        spec,
    );

    assert!(!kb.writes_allowed());
    let err = kb.write_actuation_mm(0, 0, 1.2).unwrap_err();
    assert!(
        err.contains("Device tab"),
        "expected lock error to point to Device tab, got: {err}"
    );

    kb.set_allow_unverified(true);
    assert!(kb.writes_allowed());
    assert!(kb.write_actuation_mm(0, 0, 1.2).is_ok());

    kb.set_allow_unverified(false);
    assert!(!kb.writes_allowed());
    assert!(kb.write_actuation_mm(0, 0, 1.2).is_err());
}

#[test]
fn unique_profile_name_uses_safe_suffix_and_respects_length_limit() {
    use crate::profile::unique_profile_name;

    let dir = std::env::temp_dir().join(format!("madlad-uniq-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    std::fs::write(dir.join("FPS.json"), "{}").unwrap();
    std::fs::write(dir.join("FPS_2.json"), "{}").unwrap();
    let next = unique_profile_name(&dir, "FPS");
    assert_eq!(next, "FPS_3");
    assert!(safe_profile_name(&next).is_ok());

    let max_name = "A".repeat(40);
    std::fs::write(dir.join(format!("{max_name}.json")), "{}").unwrap();
    let long_next = unique_profile_name(&dir, &max_name);
    assert!(long_next.len() <= 40, "name exceeded 40 chars: {long_next}");
    assert!(long_next.ends_with("_2"));
    assert!(safe_profile_name(&long_next).is_ok());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sampler_clear_preview_prevents_stale_preview_running_after_cal_close() {
    use crate::device::{Mad68, OpenOptions};
    use crate::sampler::Sampler;
    use std::sync::{Arc, Mutex};

    let spec = crate::devices::default_board();
    let mock = MockKeyboard::new(spec.rows, spec.cols);
    let mut kb = Mad68::from_transport(
        Box::new(mock),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec,
    );

    let sampler = Sampler::new(std::env::temp_dir(), 0.03);
    let order: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(Vec::new()));

    // Queue a slider preview, then clear previews and submit CalClose restore.
    let o1 = Arc::clone(&order);
    sampler.submit_latest_preview(move |_kb| {
        o1.lock().unwrap().push("stale_preview");
        Ok(())
    });
    assert!(sampler.has_pending_preview());

    sampler.clear_preview();
    assert!(!sampler.has_pending_preview());

    let o2 = Arc::clone(&order);
    sampler.submit_async(
        move |_kb| {
            o2.lock().unwrap().push("restore");
            Ok(())
        },
        |_| {},
    );
    sampler.drain_jobs_for_test(&mut kb);

    assert_eq!(*order.lock().unwrap(), vec!["restore"]);

    // Subsequent previews after clear_preview still execute normally.
    let o3 = Arc::clone(&order);
    sampler.submit_latest_preview(move |_kb| {
        o3.lock().unwrap().push("fresh_preview");
        Ok(())
    });
    sampler.drain_jobs_for_test(&mut kb);
    assert_eq!(*order.lock().unwrap(), vec!["restore", "fresh_preview"]);
}

#[test]
fn atomic_write_handles_rapid_and_concurrent_updates_cleanly() {
    let dir = std::env::temp_dir().join(format!("madlad-atomic-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let handles: Vec<_> = (0..4)
        .map(|t| {
            let d = dir.clone();
            std::thread::spawn(move || {
                let target = d.join(format!("file-{t}.json"));
                for i in 0..25 {
                    let body = format!("{{\"t\":{t},\"i\":{i}}}");
                    crate::paths::atomic_write(&target, body.as_bytes()).unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }

    for t in 0..4 {
        let content = std::fs::read_to_string(dir.join(format!("file-{t}.json"))).unwrap();
        assert_eq!(content, format!("{{\"t\":{t},\"i\":24}}"));
    }
    let leftover_tmp = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .any(|e| e.file_name().to_string_lossy().ends_with(".tmp"));
    assert!(!leftover_tmp, "temporary files should not remain");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn backup_restore_checks_color_bounds_tolerance_and_persists_to_flash() {
    use crate::backup::{apply_restore, emergency_backup, plan_restore};
    use crate::device::{Mad68, OpenOptions};
    use crate::protocol::FlashOp;
    use std::sync::Arc;

    let spec = crate::devices::default_board();
    let mock = Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec,
    );

    let dir = std::env::temp_dir().join(format!("madlad-restore-test-{}", std::process::id()));
    let path = emergency_backup(&kb, &dir).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();

    // Small RGB delta within COLOR_TOLERANCE should not trigger a false diff.
    json["features"]["key_colors"][0] = serde_json::json!([250, 250, 250]);
    let tol_changes = plan_restore(&kb, &json).unwrap();
    assert!(
        tol_changes.key_colors.is_none(),
        "color delta within tolerance should not diff"
    );

    // Mismatched key_colors length must be rejected.
    let mut bad_len = json.clone();
    bad_len["features"]["key_colors"] = serde_json::json!(vec![[255u8, 255, 255]; 10]);
    assert!(plan_restore(&kb, &bad_len).is_err());

    // Real actuation + lighting changes must commit to flash & save lighting.
    json["actuation"][0]["mm"] = serde_json::json!(0.80);
    json["features"]["key_colors"][0] = serde_json::json!([0, 0, 255]);
    let changes = plan_restore(&kb, &json).unwrap();
    assert_eq!(changes.actuation.len(), 1);
    assert!(changes.key_colors.is_some());

    apply_restore(&mut kb, &changes).unwrap();
    let st = mock.state.lock().unwrap();
    let ops: Vec<u8> = st.sent_flash_ops.iter().map(|&(_, op)| op).collect();
    assert!(
        ops.contains(&(FlashOp::Erase as u8)) && ops.contains(&(FlashOp::Write as u8)),
        "apply_restore must commit actuation/RT changes to flash via vendor Erase..Write sequence"
    );
    assert_eq!(
        st.save_lighting_calls, 1,
        "apply_restore must persist lighting changes via save_lighting"
    );
}

#[test]
fn dks_toggle_stage_keeps_bits_in_sync_with_status() {
    use crate::features::DksAction;

    let mut act = DksAction::from_keycode(0x04, 0);
    act.toggle_stage(0);
    act.toggle_stage(2);
    assert_eq!(act.status, 0b0101);
    assert_eq!(act, DksAction::from_keycode(0x04, 0b0101));

    act.toggle_stage(0);
    assert_eq!(act.status, 0b0100);
    assert_eq!(act, DksAction::from_keycode(0x04, 0b0100));
}

#[cfg(windows)]
#[test]
fn instance_event_name_matches_before_and_after_data_dir_creation() {
    let dir = std::env::temp_dir().join(format!("madlad-inst-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let before = crate::instance::event_name(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let after = crate::instance::event_name(&dir);
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(before, after);
}

#[test]
fn board_names_contain_no_escaped_spaces() {
    let b1 = crate::devices::lookup(0x10B8).unwrap();
    assert_eq!(b1.name, "MAD 68 LIGHT");
    let b2 = crate::devices::lookup(0x10BC).unwrap();
    assert_eq!(b2.name, "MAD 60 Pro");
    assert!(!b2.verified);
}

#[test]
fn profile_plan_reapplies_actuation_for_advanced_keys_and_persist_skips_volatile_pass() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;
    use crate::features::AdvancedKey;
    use crate::protocol::{FlashOp, Vendor};
    use std::sync::Arc;

    let spec = default_board();
    let mock = Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec.clone(),
    );

    // Profile actuation (1.50 mm) already matches device, ONLY advanced_keys differs!
    let mut prof = default_profile("SOCD");
    prof.light = Some(mock.state.lock().unwrap().light.clone());
    prof.key_colors = None;
    prof.performance = None;
    prof.advanced_keys = Some(vec![AdvancedKey {
        index: 0,
        mode: "SOCD".into(),
        id: 0,
        rs_apc_lv: 30,
        gapc_sw: 0,
        rt_sw: 1,
        key1_row: 2,
        key1_col: 1,
        key2_row: 2,
        key2_col: 3,
        layer: 0,
    }]);

    let plan = prof.plan(&mut kb, false).unwrap();
    assert_eq!(plan.actuation_changes, 0);
    assert_eq!(plan.advanced_keys.len(), 1);
    assert!(
        plan.actuation.is_some(),
        "plan must force actuation re-write whenever advanced_keys is non-empty"
    );

    // Also test direct persist=true skips redundant volatile pass & readback for Some(actuation)
    // and Some(rapid_trigger), while restoring bound keys after write_advanced_key!
    prof.rapid_trigger.default.enabled = true;
    let plan2 = prof.plan(&mut kb, false).unwrap();
    assert!(plan2.actuation.is_some());
    assert!(plan2.rapid_trigger.is_some());

    {
        let mut st = mock.state.lock().unwrap();
        st.sent_flash_ops.clear();
        st.actuation_read_packets = 0;
        st.rt_read_packets = 0;
    }

    plan2.execute(&mut kb, true).unwrap();

    let st = mock.state.lock().unwrap();
    assert_eq!(
        st.actuation_read_packets, 0,
        "persist=true should not read back actuation when plan.actuation is Some"
    );
    assert_eq!(
        st.rt_read_packets, 0,
        "persist=true should not read back rapid trigger when plan.rapid_trigger is Some"
    );
    let act_ops: Vec<u8> = st
        .sent_flash_ops
        .iter()
        .filter(|&&(v, _)| v == Vendor::BufferTogTh as u8)
        .map(|&(_, op)| op)
        .collect();
    assert_eq!(
        act_ops.first().copied(),
        Some(FlashOp::Erase as u8),
        "first actuation bulk write on persist=true must be Erase (no prior volatile pass)"
    );
    assert_eq!(act_ops.last().copied(), Some(FlashOp::Write as u8));
    // Bound keys (2,1) and (2,3) were reset to 2.0 by mock firmware on Rs Set, and must
    // be restored back to 1.50 mm by the subsequent actuation bulk write!
    assert!((st.actuation[2 * spec.cols + 1] - 1.5).abs() < 1e-4);
    assert!((st.actuation[2 * spec.cols + 3] - 1.5).abs() < 1e-4);
}

#[test]
fn backup_restore_reapplies_actuation_when_advanced_keys_change() {
    use crate::backup::{apply_restore, emergency_backup, plan_restore};
    use crate::device::{Mad68, OpenOptions};
    use crate::features::AdvancedKey;
    use std::sync::Arc;

    let spec = crate::devices::default_board();
    let mock = Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec.clone(),
    );

    let dir = std::env::temp_dir().join(format!("madlad-ak-bk-test-{}", std::process::id()));
    let path = emergency_backup(&kb, &dir).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    // Actuation matches live board (all 1.5 mm), only advanced_keys[0] differs.
    json["advanced_keys"][0] = serde_json::to_value(AdvancedKey {
        index: 0,
        mode: "RS".into(),
        id: 0,
        rs_apc_lv: 30,
        gapc_sw: 0,
        rt_sw: 1,
        key1_row: 2,
        key1_col: 1,
        key2_row: 2,
        key2_col: 3,
        layer: 0,
    })
    .unwrap();

    let changes = plan_restore(&kb, &json).unwrap();
    assert_eq!(changes.advanced_keys.len(), 1);
    assert_eq!(
        changes.actuation.len(),
        spec.total_keys(),
        "plan_restore must include full backup actuation table when advanced_keys changes"
    );

    apply_restore(&mut kb, &changes).unwrap();
    let st = mock.state.lock().unwrap();
    assert!(
        (st.actuation[2 * spec.cols + 1] - 1.5).abs() < 1e-4
            && (st.actuation[2 * spec.cols + 3] - 1.5).abs() < 1e-4,
        "apply_restore must restore bound-key actuation after write_advanced_key"
    );
}

#[test]
fn keymap_mask_ignores_kc_trns_and_read_full_config_avoids_duplicate_keymap_read() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;
    use crate::sampler::read_full_config;
    use std::sync::Arc;

    let spec = default_board();
    let mock = Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    {
        let mut st = mock.state.lock().unwrap();
        // Real key at slot 0 (layer 0 = 0x0004 'A').
        st.keymap[1] = 0x04;
        // Absent ANSI slot 32 (row 2, col 2) has KC_TRNS (0x0001) on layer 1.
        let l1_base = spec.total_keys() * 2;
        st.keymap[l1_base + 32 * 2 + 1] = 0x01;
    }

    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec.clone(),
    );

    let km_mask = kb.keymap_mask(None).unwrap();
    assert!(km_mask[0], "0x0004 must be treated as populated");
    assert!(
        !km_mask[32],
        "0x0001 (KC_TRNS) must NOT be treated as populated"
    );

    // read_full_config should read the keymap buffer only once (not a second time in populated_mask).
    mock.state.lock().unwrap().keymap_read_packets = 0;
    let cfg = read_full_config(&mut kb).unwrap();
    let expected_packets = kb.keymap_size().div_ceil(28);
    assert_eq!(
        mock.state.lock().unwrap().keymap_read_packets,
        expected_packets,
        "read_full_config must reuse already-read keymap for populated_mask"
    );
    assert!(cfg.populated[0]);
    assert!(!cfg.populated[32]);

    // Writing a keycode on slot 32 must invalidate populated_cache so the next read sees it.
    kb.write_keycode(0, 2, 2, 0x0006).unwrap();
    let refreshed = kb.populated_mask();
    assert!(
        refreshed[32],
        "write_keycode must invalidate populated_cache"
    );
}

#[test]
fn switcher_reconnect_settle_backoff_reset_and_verified_vs_restored() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;
    use crate::switcher::Switcher;
    use std::time::{Duration, Instant};

    let dir = std::env::temp_dir().join(format!("madlad-sw-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut prof = default_profile("Gaming");
    prof.key_colors = None;
    prof.light = None;
    prof.advanced_keys = None;
    prof.performance = None;
    prof.save(&dir.join("Gaming.json")).unwrap();

    let sw = Switcher::new(
        dir.clone(),
        dir.join("switcher.json"),
        dir.join("switcher.log"),
        false,
    );
    sw.set_active_profile_hint(Some("Gaming".into()));

    let t0 = Instant::now();
    // Connected initially -> disconnected -> backoff accumulates -> reconnects.
    assert!(!sw.step_connection_for_test(t0, true, 1));
    assert!(!sw.step_connection_for_test(t0 + Duration::from_secs(1), false, 1));
    sw.set_backoff_for_test(Some(t0 + Duration::from_secs(60)), 3);

    // Reconnect detected: must reset backoff immediately and schedule RECONNECT_SETTLE (1s).
    let t_reconn = t0 + Duration::from_secs(2);
    assert!(!sw.step_connection_for_test(t_reconn, true, 2));
    let (restore_at, retry_after, failures) = sw.state_for_test();
    assert!(restore_at.is_some(), "reconnect must arm settle window");
    assert!(
        retry_after.is_none() && failures == 0,
        "reconnect must reset retry backoff"
    );

    // Before 1s settle window elapses: not ready, and poll_once returns None early.
    assert!(!sw.step_connection_for_test(t_reconn + Duration::from_millis(500), true, 2));
    assert!(sw.poll_once().is_none());

    // Once settle window elapses: ready to restore!
    assert!(sw.step_connection_for_test(t_reconn + Duration::from_secs(1), true, 2));

    // Board already matches Gaming (1.50 mm) -> "verified after reconnect" with 0 writes.
    let spec = default_board();
    let mock = std::sync::Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(std::sync::Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec,
    );
    let ev_match = sw.restore_after_reconnect_on_kb_for_test(&mut kb).unwrap();
    assert!(ev_match.ok);
    assert_eq!(ev_match.writes, 0);
    assert_eq!(ev_match.note, "verified after reconnect");

    // Mutate board actuation so it differs -> "restored after reconnect" with >0 writes.
    mock.state.lock().unwrap().actuation[0] = 0.40;
    let ev_diff = sw.restore_after_reconnect_on_kb_for_test(&mut kb).unwrap();
    assert!(ev_diff.ok);
    assert!(ev_diff.writes > 0);
    assert_eq!(ev_diff.note, "restored after reconnect");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn keycode_names_layer_ranges_disambiguation_and_parse_key_roundtrip() {
    use crate::keycodes::{
        basic_name, kc_name, kc_title, parse_key, EXPAND_KEYS, RGB_KEYS, SIDE_KEYS, SYSTEM_KEYS,
    };

    assert_eq!(basic_name(0x00), Some("XXXX"));
    assert_eq!(basic_name(0x01), Some("----"));
    assert_eq!(kc_name(0x0000), "");
    assert_eq!(kc_name(0x0001), "Trans");
    assert_eq!(parse_key("Trans"), Some(0x0001));
    assert_eq!(parse_key("----"), Some(0x0001));
    assert_eq!(parse_key("None"), Some(0x0000));
    assert_eq!(parse_key("XXXX"), Some(0x0000));

    // Disambiguated legends
    assert_eq!(kc_name(0xBD), "ScrBr+");
    assert_eq!(kc_name(0xBE), "ScrBr-");
    assert_eq!(kc_name(0x7827), "Bri+");
    assert_eq!(kc_name(0x7828), "Bri-");
    assert_eq!(kc_name(0xB6), "WBack");
    assert_eq!(kc_name(0x2A), "Back");
    assert_eq!(kc_name(0xB5), "WHome");
    assert_eq!(kc_name(0x4A), "Home");

    // All 5 layer ranges in kc_name & kc_title
    for (kc, expect_name) in [
        (0x5201, "TO(1)"),
        (0x5221, "Fn1"),
        (0x5242, "DF(2)"),
        (0x5263, "TG(3)"),
        (0x5281, "OSL(1)"),
    ] {
        assert_eq!(kc_name(kc), expect_name);
        assert!(
            !kc_title(kc).starts_with("0x"),
            "missing title for {kc:#06x}"
        );
        assert_eq!(parse_key(&kc_name(kc)), Some(kc));
    }

    // Round-trip every kc_name output across basic, F13-F24, modifiers, media/mouse, special tables, and macros.
    let mut sample_codes: Vec<u16> = (0x01..=0x73)
        .chain(0xA5..=0xBE)
        .chain([0xC1, 0xC2])
        .chain(0xCD..=0xDC)
        .chain(0xE0..=0xE7)
        .chain(0x7700..=0x770F)
        .chain([0x7825, 0x7826])
        .collect();
    for sk in RGB_KEYS
        .iter()
        .chain(SIDE_KEYS.iter())
        .chain(EXPAND_KEYS.iter())
        .chain(SYSTEM_KEYS.iter())
    {
        sample_codes.push(sk.keycode);
    }
    for kc in sample_codes {
        if kc == 0x0000 {
            continue;
        }
        let name = kc_name(kc);
        if name.starts_with("0x") {
            continue;
        }
        assert_eq!(
            parse_key(&name),
            Some(kc),
            "parse_key({name:?}) failed to round-trip keycode {kc:#06x}"
        );
    }
}

#[test]
fn build_layout_requires_five_rows_guess_cols_precedence_and_brightness_clamp() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::{default_board, guess_cols};
    use crate::features::LightInfo;
    use crate::protocol::BRIGHTNESS_MAX;
    use crate::ui::keyboard::build_layout;

    // Non-5-row board must not use 60%/65% fit_layout tables.
    let (grid, guessed) = build_layout(4, 15, &[true; 60]);
    assert!(!guessed);
    assert_eq!(grid.len(), 4);
    assert_eq!(grid[0].len(), 15);

    // "68" before "60" must return 15 immediately.
    assert_eq!(guess_cols(Some("MAD68 60Hz")), 15);
    assert_eq!(guess_cols(Some("NANO68_60")), 15);

    // Profile::plan clamps brightness > BRIGHTNESS_MAX (210) so it matches a board at 210.
    let spec = default_board();
    let mock = std::sync::Arc::new(MockKeyboard::new(spec.rows, spec.cols));
    mock.state.lock().unwrap().light.brightness = BRIGHTNESS_MAX;
    let mut kb = Mad68::from_transport(
        Box::new(SharedMockTransport(std::sync::Arc::clone(&mock))),
        OpenOptions::default(),
        spec,
    );
    let mut prof = default_profile("Bright");
    prof.light = Some(LightInfo {
        brightness: 255,
        ..mock.state.lock().unwrap().light.clone()
    });
    prof.key_colors = None;
    prof.advanced_keys = None;
    prof.performance = None;
    let plan = prof.plan(&mut kb, false).unwrap();
    assert!(
        plan.light.is_none(),
        "brightness 255 should clamp to BRIGHTNESS_MAX (210) and match live board"
    );
}
