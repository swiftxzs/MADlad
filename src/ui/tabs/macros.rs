use egui::{Color32, RichText};
use std::time::Instant;

use crate::features::MacroStep;
use crate::keycodes::{kc_name, parse_key};
use crate::ui::state::{MacroDraft, SharedViewRefs};
use crate::ui::tabs::TabAction;
use crate::ui::theme::{danger_btn, panel_frame, primary_btn, subpanel_frame, ACCENT, INK, INK_2, INK_3};

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    draft: &mut MacroDraft,
    actions: &mut Vec<TabAction>,
) {
    // Capture keyboard events natively while recording in egui!
    if draft.recording {
        let events = ui.input(|i| i.events.clone());
        for ev in events {
            if let egui::Event::Key {
                key,
                pressed,
                repeat: false,
                ..
            } = ev
            {
                let now = Instant::now();
                if let Some(prev) = draft.last_rec_at {
                    let dt = now.duration_since(prev).as_millis() as u32;
                    if !draft.steps.is_empty() && dt > 5 {
                        draft.steps.push(MacroStep::delay(dt));
                    }
                }
                draft.last_rec_at = Some(now);
                if let Some(kc) = egui_key_to_hid(key) {
                    draft.steps.push(MacroStep::key(
                        if pressed { "down" } else { "up" },
                        kc,
                    ));
                }
            }
        }
    }

    let empty_macros: Vec<Vec<MacroStep>> = vec![Vec::new(); 16];
    let macros = shared
        .config
        .map(|c| c.macros.as_slice())
        .unwrap_or(&empty_macros);

    ui.columns(3, |cols| {
        // Left: Macro slots M1..M16
        panel_frame().show(&mut cols[0], |ui| {
            ui.label(RichText::new("MACRO FUNCTIONS").size(11.0).strong().color(INK_3));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("macro_slots").max_height(460.0).show(ui, |ui| {
                for i in 0..16 {
                    let selected = draft.selected_slot == i;
                    let step_count = macros.get(i).map(|m| m.len()).unwrap_or(0);
                    let lbl = if step_count > 0 {
                        format!("M{}   ({})", i + 1, step_count)
                    } else {
                        format!("M{}", i + 1)
                    };
                    let btn = egui::Button::new(
                        RichText::new(lbl).color(if selected { crate::ui::theme::ON_ACCENT } else { INK_2 }),
                    )
                    .fill(if selected {
                        ACCENT
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 10)
                    })
                    .min_size(egui::Vec2::new(ui.available_width(), 30.0));
                    if ui.add(btn).clicked() {
                        draft.selected_slot = i;
                        draft.steps = macros.get(i).cloned().unwrap_or_default();
                        draft.recording = false;
                    }
                }
            });
        });

        // Middle: Steps & controls
        panel_frame().show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                let rec_lbl = if draft.recording {
                    "Stop Record"
                } else {
                    "Start Record"
                };
                let rec_clicked = if draft.recording {
                    primary_btn(ui, rec_lbl).clicked()
                } else {
                    ui.button(rec_lbl).clicked()
                };
                if rec_clicked {
                    draft.recording = !draft.recording;
                    draft.last_rec_at = Some(Instant::now());
                    actions.push(TabAction::Toast(
                        if draft.recording {
                            "recording - type now, click Stop when done".into()
                        } else {
                            "recording stopped".into()
                        },
                        false,
                    ));
                }
                if ui.button("Clear All").clicked() {
                    draft.steps.clear();
                }
                if primary_btn(ui, "Save").clicked() {
                    actions.push(TabAction::SaveMacroSlot {
                        index: draft.selected_slot,
                        steps: draft.steps.clone(),
                    });
                }
            });

            ui.add_space(10.0);
            let mut remove_idx: Option<usize> = None;
            egui::ScrollArea::vertical().id_salt("macro_steps").max_height(360.0).show(ui, |ui| {
                if draft.steps.is_empty() {
                    ui.label(
                        RichText::new("No steps. Record, or add them by hand.")
                            .color(INK_3)
                            .size(12.5),
                    );
                } else {
                    for (idx, s) in draft.steps.iter().enumerate() {
                        subpanel_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let dir = match s.kind.as_str() {
                                    "down" => "DOWN",
                                    "up" => "UP",
                                    "delay" => "WAIT",
                                    "text" => "TEXT",
                                    _ => "TAP",
                                };
                                ui.label(RichText::new(dir).strong().color(INK_2));
                                let content = match s.kind.as_str() {
                                    "text" => s.text.clone(),
                                    "delay" => format!("{} ms", s.delay_ms),
                                    _ => kc_name(s.keycode),
                                };
                                ui.label(RichText::new(content).color(INK));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if danger_btn(ui, "X").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    },
                                );
                            });
                        });
                    }
                }
            });
            if let Some(i) = remove_idx {
                draft.steps.remove(i);
            }

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("me_kind")
                    .width(80.0)
                    .selected_text(&draft.add_kind)
                    .show_ui(ui, |ui| {
                        for k in ["tap", "down", "up", "delay", "text"] {
                            if ui.selectable_label(draft.add_kind == k, k).clicked() {
                                draft.add_kind = k.to_string();
                            }
                        }
                    });
                if draft.add_kind == "delay" {
                    ui.add(
                        egui::DragValue::new(&mut draft.add_delay_ms)
                            .range(0..=65000)
                            .suffix(" ms"),
                    );
                } else {
                    let hint = if draft.add_kind == "text" {
                        "text"
                    } else {
                        "key (e.g. A, Enter, 0x2c)"
                    };
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.add_key_text)
                            .hint_text(hint)
                            .desired_width(120.0),
                    );
                }
                if ui.button("Add step").clicked() {
                    match draft.add_kind.as_str() {
                        "delay" => draft.steps.push(MacroStep::delay(draft.add_delay_ms)),
                        "text" => draft.steps.push(MacroStep::text(&draft.add_key_text)),
                        kind => {
                            if let Some(kc) = parse_key(&draft.add_key_text) {
                                draft.steps.push(MacroStep::key(kind, kc));
                            } else {
                                actions.push(TabAction::Toast("unrecognised key".into(), true));
                            }
                        }
                    }
                }
            });
        });

        // Right: Macro info
        panel_frame().show(&mut cols[2], |ui| {
            ui.label(RichText::new("MACRO SETTING").size(11.0).strong().color(INK_3));
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Macros live on the keyboard and are shared by every profile. Bind any M1..M16 slot to a key from the Remap -> Macro Key tab.",
                )
                .color(INK_3)
                .size(12.5),
            );
        });
    });
}

fn egui_key_to_hid(key: egui::Key) -> Option<u16> {
    use egui::Key::*;
    Some(match key {
        A => 0x04, B => 0x05, C => 0x06, D => 0x07, E => 0x08, F => 0x09,
        G => 0x0A, H => 0x0B, I => 0x0C, J => 0x0D, K => 0x0E, L => 0x0F,
        M => 0x10, N => 0x11, O => 0x12, P => 0x13, Q => 0x14, R => 0x15,
        S => 0x16, T => 0x17, U => 0x18, V => 0x19, W => 0x1A, X => 0x1B,
        Y => 0x1C, Z => 0x1D,
        Num1 => 0x1E, Num2 => 0x1F, Num3 => 0x20, Num4 => 0x21, Num5 => 0x22,
        Num6 => 0x23, Num7 => 0x24, Num8 => 0x25, Num9 => 0x26, Num0 => 0x27,
        Enter => 0x28, Escape => 0x29, Backspace => 0x2A, Tab => 0x2B, Space => 0x2C,
        Minus => 0x2D, Equals => 0x2E, OpenBracket => 0x2F, CloseBracket => 0x30,
        Backslash => 0x31, Semicolon => 0x33, Quote => 0x34, Backtick => 0x35,
        Comma => 0x36, Period => 0x37, Slash => 0x38,
        F1 => 0x3A, F2 => 0x3B, F3 => 0x3C, F4 => 0x3D, F5 => 0x3E, F6 => 0x3F,
        F7 => 0x40, F8 => 0x41, F9 => 0x42, F10 => 0x43, F11 => 0x44, F12 => 0x45,
        Insert => 0x49, Home => 0x4A, PageUp => 0x4B, Delete => 0x4C, End => 0x4D,
        PageDown => 0x4E, ArrowRight => 0x4F, ArrowLeft => 0x50, ArrowDown => 0x51,
        ArrowUp => 0x52,
        _ => return None,
    })
}
