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
    let dir = std::env::temp_dir().join(format!("openmad-rs-test-{}", std::process::id()));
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
    assert_eq!(cfg.resolve(Some(&app("notepad.exe"))).as_deref(), Some("Typing"));
    assert_eq!(cfg.resolve(None).as_deref(), Some("Typing"));
}

#[test]
fn settings_a_profile_does_not_mention_stay_unset() {
    let p: PerformanceSettings = serde_json::from_str(r#"{"dead_band_top":0.2}"#).unwrap();
    assert_eq!((p.nkro_switch, p.game_mode, p.bottom_optimize), (None, None, None));
    assert_eq!(serde_json::to_value(&p).unwrap().as_object().unwrap().len(), 1);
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
    for bad in ["CON", "con", "PRN", "AUX", "NUL", "COM1", "com9", "LPT1", "lpt9"] {
        assert!(safe_profile_name(bad).is_err(), "{bad:?} should be rejected");
    }
}

#[test]
fn macro_delay_clamp_never_emits_nul_terminator() {
    let steps = vec![MacroStep::delay(u32::MAX), MacroStep::delay(65025), MacroStep::delay(65024)];
    let bytes = encode_macro(&steps).unwrap();
    assert!(!bytes.contains(&0x00), "encoded delay must never contain 0x00");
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
    assert!(Mad68::check_packet_policy(&pkt, true, true, true, true, true, Some(12), "test").is_err());

    // Unknown vendor sub-command on CUSTOM_CHANNEL is refused.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::GetKeyboardValue as u8;
    pkt[1] = CUSTOM_CHANNEL;
    pkt[2] = 0xFE;
    assert!(Mad68::check_packet_policy(&pkt, true, true, true, true, true, Some(12), "test").is_err());

    // VialPrefix + TapDanceSet must obey the unverified board/firmware lock.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::VialPrefix as u8;
    pkt[1] = Vendor::ENTRY_OP;
    pkt[2] = Vendor::TapDanceSet as u8;
    assert!(Mad68::check_packet_policy(&pkt, true, false, false, true, false, Some(12), "test").is_err());
    assert!(Mad68::check_packet_policy(&pkt, true, false, false, false, true, Some(99), "test").is_err());
    assert!(Mad68::check_packet_policy(&pkt, true, false, false, true, true, Some(12), "test").is_ok());
    assert!(Mad68::check_packet_policy(&pkt, false, false, true, true, true, Some(12), "test").is_err());

    // Unknown VialPrefix sub-command is refused.
    let mut pkt = [0u8; REPORT_SIZE];
    pkt[0] = Cmd::VialPrefix as u8;
    pkt[1] = 0x99;
    assert!(Mad68::check_packet_policy(&pkt, true, true, true, true, true, Some(12), "test").is_err());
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
    keymap: Vec<u8>,
    macros: Vec<u8>,
    actuation: Vec<f32>,
    rt: Vec<(bool, f32, f32)>,
    colors: Vec<[u8; 3]>,
    light: crate::features::LightInfo,
    dead_band: crate::features::DeadBand,
    feature: crate::features::KeyboardFeature,
    game_mode: u8,
    bottom_optimize: u8,
    sent_flash_ops: Vec<u8>,
    pending_reply: Option<[u8; crate::protocol::REPORT_SIZE]>,
}

impl MockKeyboard {
    fn new(rows: usize, cols: usize) -> Self {
        let total = rows * cols;
        Self {
            state: std::sync::Mutex::new(MockState {
                keymap: vec![0x00; 4 * total * 2],
                macros: vec![0x00; 64],
                actuation: vec![1.5; total],
                rt: vec![(false, 0.5, 0.5); total],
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
                sent_flash_ops: Vec::new(),
                pending_reply: None,
            }),
        }
    }
}

impl crate::device::HidTransport for MockKeyboard {
    fn write_report(&self, data: &[u8]) -> Result<usize, String> {
        use crate::protocol::{
            travel_bytes, Cmd, Vendor, BULK_FLASH_OP_AT, BULK_OFFSET_AT, BULK_READ_DATA_AT,
            BULK_SIZE_AT, CUSTOM_CHANNEL, KNOWN_PROTOCOL_VERSION, REPORT_SIZE,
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
            Some(Cmd::DynamicKeymapMacroGetBufferSize) => {
                let [hi, lo] = (st.macros.len() as u16).to_be_bytes();
                reply[1] = hi;
                reply[2] = lo;
            }
            Some(Cmd::DynamicKeymapGetBuffer) => {
                let off = u16::from_be_bytes([pkt[1], pkt[2]]) as usize;
                let sz = pkt[3] as usize;
                reply[1..4].copy_from_slice(&pkt[1..4]);
                let end = (off + sz).min(st.keymap.len());
                if off < end {
                    reply[4..4 + (end - off)].copy_from_slice(&st.keymap[off..end]);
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
                        let off = u16::from_be_bytes([pkt[BULK_OFFSET_AT], pkt[BULK_OFFSET_AT + 1]])
                            as usize;
                        let count = pkt[BULK_SIZE_AT] as usize;
                        for i in 0..count {
                            let (en, rel, prs) = st.rt.get(off + i).copied().unwrap_or((false, 0.5, 0.5));
                            let b = BULK_READ_DATA_AT + i * 5;
                            reply[b] = if en { 1 } else { 0 };
                            reply[b + 1..b + 3].copy_from_slice(&travel_bytes(rel));
                            reply[b + 3..b + 5].copy_from_slice(&travel_bytes(prs));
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
                        // Return inactive advanced key slot.
                    }
                    _ => {}
                }
            }
            Some(Cmd::SetKeyboardValue) if pkt[1] == CUSTOM_CHANNEL => {
                reply[1] = CUSTOM_CHANNEL;
                reply[2] = pkt[2];
                if matches!(
                    Vendor::from_u8(pkt[2]),
                    Some(Vendor::BufferTogTh) | Some(Vendor::BufferRt)
                ) {
                    st.sent_flash_ops.push(pkt[BULK_FLASH_OP_AT]);
                }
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
fn bulk_actuation_write_only_triggers_flash_erase_on_final_chunk() {
    use crate::device::{Mad68, OpenOptions};
    use crate::devices::default_board;
    use crate::protocol::FlashOp;

    let spec = default_board();
    let total = spec.total_keys();
    let mock = std::sync::Arc::new(MockKeyboard::new(spec.rows, spec.cols));

    struct ArcTransport(std::sync::Arc<MockKeyboard>);
    impl crate::device::HidTransport for ArcTransport {
        fn write_report(&self, data: &[u8]) -> Result<usize, String> {
            self.0.write_report(data)
        }
        fn read_report(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
            self.0.read_report(buf, timeout_ms)
        }
    }

    let kb = Mad68::from_transport(
        Box::new(ArcTransport(std::sync::Arc::clone(&mock))),
        OpenOptions {
            writes: true,
            ..Default::default()
        },
        spec,
    );
    let values = vec![1.5_f32; total];
    let packets = kb
        .write_actuation_bulk(&values, 0, FlashOp::EraseAndWrite)
        .unwrap();
    assert!(packets > 1, "75 keys should span multiple chunks");
    let ops = mock.state.lock().unwrap().sent_flash_ops.clone();
    assert_eq!(ops.len(), packets);
    assert!(ops[..ops.len() - 1].iter().all(|&op| op == FlashOp::Normal as u8));
    assert_eq!(*ops.last().unwrap(), FlashOp::EraseAndWrite as u8);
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
    assert!(plan.light.is_some(), "RGB-only light change must be detected");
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

    let dir = std::env::temp_dir().join(format!("openmad-rs-bk-test-{}", std::process::id()));
    let path = emergency_backup(&kb, &dir).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let changes = plan_restore(&kb, &json).unwrap();
    assert_eq!(changes.total(), 0, "fresh emergency backup should match device");

    // Corrupt keymap sha256 and ensure plan_restore rejects it.
    json["keymap"]["sha256"] = serde_json::Value::String("deadbeef".into());
    assert!(plan_restore(&kb, &json).is_err());
}
