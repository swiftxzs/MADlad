use egui::{CornerRadius, RichText, Vec2};
use std::time::Instant;

use crate::features::MacroStep;
use crate::keycodes::{kc_name, parse_key};
use crate::ui::state::{MacroDraft, SharedViewRefs};
use crate::ui::tabs::TabAction;
use crate::ui::theme::{
    mono, panel_frame, primary_btn, primary_btn_enabled, section_heading, ACCENT, DANGER, INK,
    INK_2, INK_3, NESTED_BG, ON_ACCENT, RADIUS_CONTROL,
};

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    draft: &mut MacroDraft,
    actions: &mut Vec<TabAction>,
) {
    // Capture keyboard events (including Ctrl/Shift/Alt transitions) only when
    // recording and no text field has focus.
    if draft.recording && !ui.ctx().wants_keyboard_input() {
        let (cur_mods, events) = ui.input(|i| (i.modifiers, i.events.clone()));
        let push_step = |draft: &mut MacroDraft, kind: &str, kc: u16| {
            let now = Instant::now();
            if let Some(prev) = draft.last_rec_at {
                let dt = now.duration_since(prev).as_millis() as u32;
                if !draft.steps.is_empty() && dt > 5 {
                    draft.steps.push(MacroStep::delay(dt));
                }
            }
            draft.last_rec_at = Some(now);
            draft.steps.push(MacroStep::key(kind, kc));
            draft.dirty = true;
        };

        // Note: on Windows `egui::Modifiers::command` mirrors `ctrl`; only track
        // `ctrl`, `shift`, `alt` so LCtl is never double-emitted.
        let prev_mods = draft.rec_modifiers;
        let mod_pairs = [
            (prev_mods.ctrl, cur_mods.ctrl, 0xE0u16),
            (prev_mods.shift, cur_mods.shift, 0xE1u16),
            (prev_mods.alt, cur_mods.alt, 0xE2u16),
        ];
        for (was, is, kc) in mod_pairs {
            if !was && is {
                push_step(draft, "down", kc);
            }
        }
        for ev in events {
            if let egui::Event::Key {
                key,
                pressed,
                repeat: false,
                ..
            } = ev
            {
                if let Some(kc) = egui_key_to_hid(key) {
                    push_step(draft, if pressed { "down" } else { "up" }, kc);
                }
            }
        }
        for (was, is, kc) in mod_pairs {
            if was && !is {
                push_step(draft, "up", kc);
            }
        }
        draft.rec_modifiers = cur_mods;
    }

    let macros: &[Vec<MacroStep>] = shared.config.map(|c| c.macros.as_slice()).unwrap_or(&[]);

    ui.horizontal_top(|ui| {
        // Left: compact M1..M16 slot list
        ui.allocate_ui_with_layout(
            Vec2::new(180.0, ui.available_height()),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                panel_frame().show(ui, |ui| {
                    section_heading(ui, "Slots");
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .id_salt("macro_slots")
                        .max_height(480.0)
                        .show(ui, |ui| {
                            for i in 0..16 {
                                let selected = draft.selected_slot == i;
                                let step_count = macros.get(i).map(|m| m.len()).unwrap_or(0);
                                let lbl = if step_count > 0 {
                                    format!("M{}  ({step_count})", i + 1)
                                } else {
                                    format!("M{}", i + 1)
                                };
                                let btn = egui::Button::new(
                                    RichText::new(lbl)
                                        .color(if selected { ON_ACCENT } else { INK_2 }),
                                )
                                .fill(if selected { ACCENT } else { NESTED_BG })
                                .corner_radius(CornerRadius::same(RADIUS_CONTROL))
                                .min_size(Vec2::new(ui.available_width(), 28.0));
                                if ui.add(btn).clicked() {
                                    draft.selected_slot = i;
                                    draft.steps = macros.get(i).cloned().unwrap_or_default();
                                    draft.recording = false;
                                    draft.last_rec_at = None;
                                    draft.rec_modifiers = egui::Modifiers::NONE;
                                    draft.dirty = false;
                                }
                            }
                        });
                });
            },
        );

        ui.add_space(10.0);

        // Right: full-width macro step editor
        ui.vertical(|ui| {
            panel_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let rec_lbl = if draft.recording {
                        "Stop recording"
                    } else {
                        "Record"
                    };
                    let rec_clicked = if draft.recording {
                        primary_btn(ui, rec_lbl).clicked()
                    } else {
                        ui.button(rec_lbl).clicked()
                    };
                    if rec_clicked {
                        draft.recording = !draft.recording;
                        draft.last_rec_at = None;
                        draft.rec_modifiers = if draft.recording {
                            ui.input(|i| i.modifiers)
                        } else {
                            egui::Modifiers::NONE
                        };
                        actions.push(TabAction::Toast(
                            if draft.recording {
                                "Recording — press keys, then click Stop recording".into()
                            } else {
                                "Recording stopped".into()
                            },
                            false,
                        ));
                    }
                    if ui.button("Clear all").clicked() {
                        draft.steps.clear();
                        draft.dirty = true;
                    }
                    if draft.recording {
                        ui.label(
                            RichText::new("Recording active")
                                .strong()
                                .color(ACCENT)
                                .size(12.0),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let save_lbl = if draft.dirty {
                            "Save to board *"
                        } else {
                            "Save to board"
                        };
                        let can_save = shared.snapshot.connected && !draft.recording;
                        if primary_btn_enabled(ui, can_save, save_lbl).clicked() {
                            actions.push(TabAction::SaveMacroSlot {
                                index: draft.selected_slot,
                                steps: draft.steps.clone(),
                            });
                        }
                    });
                });

                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Macros are stored on the keyboard and shared across profiles. Bind M1..M16 to a key under Remap -> Macro Key.",
                    )
                    .color(INK_3)
                    .size(12.0),
                );
                ui.add_space(10.0);

                let mut remove_idx: Option<usize> = None;
                egui::ScrollArea::vertical()
                    .id_salt("macro_steps")
                    .max_height(360.0)
                    .show(ui, |ui| {
                        if draft.steps.is_empty() {
                            ui.label(
                                RichText::new("No steps yet. Click Record or add steps below.")
                                    .color(INK_3)
                                    .size(12.5),
                            );
                        } else {
                            for (idx, s) in draft.steps.iter().enumerate() {
                                let row_bg = if idx % 2 == 0 {
                                    NESTED_BG
                                } else {
                                    egui::Color32::TRANSPARENT
                                };
                                egui::Frame::new()
                                    .fill(row_bg)
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(egui::Margin::symmetric(10, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                mono(format!("{:>2}", idx + 1), 11.5).color(INK_3),
                                            );
                                            let dir = match s.kind.as_str() {
                                                "down" => "DOWN ",
                                                "up" => "UP   ",
                                                "delay" => "WAIT ",
                                                "text" => "TEXT ",
                                                _ => "TAP  ",
                                            };
                                            ui.label(mono(dir, 12.0).color(INK_2));
                                            let content = match s.kind.as_str() {
                                                "text" => s.text.clone(),
                                                "delay" => format!("{} ms", s.delay_ms),
                                                _ => kc_name(s.keycode),
                                            };
                                            ui.label(RichText::new(content).color(INK));
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new("Remove")
                                                                    .size(11.5)
                                                                    .color(DANGER),
                                                            )
                                                            .frame(false),
                                                        )
                                                        .clicked()
                                                    {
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
                    draft.dirty = true;
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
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
                                .desired_width(160.0),
                        );
                    }
                    if ui.button("Add step").clicked() {
                        match draft.add_kind.as_str() {
                            "delay" => {
                                draft.steps.push(MacroStep::delay(draft.add_delay_ms));
                                draft.dirty = true;
                            }
                            "text" => {
                                if draft.add_key_text.is_empty() {
                                    actions.push(TabAction::Toast("Enter text first".into(), true));
                                } else {
                                    draft.steps.push(MacroStep::text(&draft.add_key_text));
                                    draft.add_key_text.clear();
                                    draft.dirty = true;
                                }
                            }
                            kind => {
                                if let Some(kc) = parse_key(&draft.add_key_text) {
                                    if kc == 0 || (kc > 0xFF && (kc & 0xFF) == 0) {
                                        actions.push(TabAction::Toast(
                                            "Keycode 0x00 cannot be used in macro steps".into(),
                                            true,
                                        ));
                                    } else {
                                        draft.steps.push(MacroStep::key(kind, kc));
                                        draft.add_key_text.clear();
                                        draft.dirty = true;
                                    }
                                } else {
                                    actions
                                        .push(TabAction::Toast("Unrecognized key name or code".into(), true));
                                }
                            }
                        }
                    }
                });
            });
        });
    });
}

fn egui_key_to_hid(key: egui::Key) -> Option<u16> {
    use egui::Key::*;
    Some(match key {
        A => 0x04,
        B => 0x05,
        C => 0x06,
        D => 0x07,
        E => 0x08,
        F => 0x09,
        G => 0x0A,
        H => 0x0B,
        I => 0x0C,
        J => 0x0D,
        K => 0x0E,
        L => 0x0F,
        M => 0x10,
        N => 0x11,
        O => 0x12,
        P => 0x13,
        Q => 0x14,
        R => 0x15,
        S => 0x16,
        T => 0x17,
        U => 0x18,
        V => 0x19,
        W => 0x1A,
        X => 0x1B,
        Y => 0x1C,
        Z => 0x1D,
        Num1 => 0x1E,
        Num2 => 0x1F,
        Num3 => 0x20,
        Num4 => 0x21,
        Num5 => 0x22,
        Num6 => 0x23,
        Num7 => 0x24,
        Num8 => 0x25,
        Num9 => 0x26,
        Num0 => 0x27,
        Enter => 0x28,
        Escape => 0x29,
        Backspace => 0x2A,
        Tab => 0x2B,
        Space => 0x2C,
        Minus => 0x2D,
        Equals => 0x2E,
        OpenBracket => 0x2F,
        CloseBracket => 0x30,
        Backslash => 0x31,
        Semicolon => 0x33,
        Quote => 0x34,
        Backtick => 0x35,
        Comma => 0x36,
        Period => 0x37,
        Slash => 0x38,
        F1 => 0x3A,
        F2 => 0x3B,
        F3 => 0x3C,
        F4 => 0x3D,
        F5 => 0x3E,
        F6 => 0x3F,
        F7 => 0x40,
        F8 => 0x41,
        F9 => 0x42,
        F10 => 0x43,
        F11 => 0x44,
        F12 => 0x45,
        Insert => 0x49,
        Home => 0x4A,
        PageUp => 0x4B,
        Delete => 0x4C,
        End => 0x4D,
        PageDown => 0x4E,
        ArrowRight => 0x4F,
        ArrowLeft => 0x50,
        ArrowDown => 0x51,
        ArrowUp => 0x52,
        _ => return None,
    })
}
