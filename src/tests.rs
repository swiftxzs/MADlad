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
