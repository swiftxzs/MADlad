use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};
use std::path::PathBuf;

use crate::features::LightInfo;
use crate::profile::safe_profile_name;
use crate::ui::state::{
    ConfirmPurpose, ModalState, TextPromptPurpose, TypedConfirmPurpose,
};
use crate::ui::theme::{
    danger_btn, mono, primary_btn, primary_btn_enabled, section_heading, subpanel_frame, ACCENT,
    BORDER_HI, DANGER, GOOD, INK, INK_2, INK_3, WARN,
};
use crate::version::app_identity;

pub enum ModalAction {
    None,
    Close,
    SaveSettings {
        start_at_login: bool,
        hide_lighting: bool,
        close_to_tray: bool,
    },
    ExportAllProfiles,
    ImportProfiles,
    CalPush {
        gain: [f32; 3],
        preview: [u8; 3],
    },
    CalSave([f32; 3]),
    CalReset,
    CalClose(LightInfo),
    SaveDeadZone {
        top_mm: f32,
        bottom_mm: f32,
    },
    PromptSubmit {
        purpose: TextPromptPurpose,
        value: String,
    },
    ConfirmAccept(ConfirmPurpose),
    TypedConfirmAccept(TypedConfirmPurpose),
    ApplyBackupRestore(PathBuf, serde_json::Value),
}

const CAL_TEST_COLORS: &[[u8; 3]] = &[
    [255, 0, 0],
    [255, 0, 255],
    [255, 255, 0],
    [255, 255, 255],
    [0, 255, 0],
    [0, 0, 255],
    [255, 128, 0],
    [128, 0, 255],
];

pub fn draw_modal(ctx: &egui::Context, modal: &mut ModalState) -> ModalAction {
    if matches!(modal, ModalState::None) {
        return ModalAction::None;
    }
    let mut act = ModalAction::None;

    // Dim and block clicks on background UI while a modal is open.
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (_rect, _resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 140));
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        act = match modal {
            ModalState::ColorCalibration { before_light, .. } => {
                ModalAction::CalClose(before_light.clone())
            }
            _ => ModalAction::Close,
        };
    }

    let title = match modal {
        ModalState::None => "",
        ModalState::Settings { .. } => "Preferences",
        ModalState::ColorCalibration { .. } => "Color calibration",
        ModalState::DeadZone { .. } => "Dead zone settings",
        ModalState::DiagReport(_) => "Board report ready",
        ModalState::AskText { title, .. } => title.as_str(),
        ModalState::AskConfirm { title, .. } => title.as_str(),
        ModalState::TypedConfirm { title, .. } => title.as_str(),
        ModalState::RestorePreview { .. } => "Restore onboard backup",
    }
    .to_string();

    egui::Window::new(title)
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .max_width(680.0)
        .show(ctx, |ui| match modal {
            ModalState::None => {}
            ModalState::Settings {
                start_at_login,
                hide_lighting,
                close_to_tray,
            } => {
                let mut changed = ui.checkbox(start_at_login, "Start when I sign in").changed();
                changed |= ui
                    .checkbox(close_to_tray, "Keep running in the tray when I close the window")
                    .on_hover_text(
                        "Off: closing the window quits the app, and auto-switching stops with it.\nOn: it keeps switching profiles from the tray icon.",
                    )
                    .changed();
                changed |= ui
                    .checkbox(hide_lighting, "Hide RGB lighting (keyboard without RGB)")
                    .on_hover_text("Only hides the controls. Profiles keep their lighting settings.")
                    .changed();
                if changed {
                    act = ModalAction::SaveSettings {
                        start_at_login: *start_at_login,
                        hide_lighting: *hide_lighting,
                        close_to_tray: *close_to_tray,
                    };
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("MADlad v{}", app_identity().version))
                        .color(INK_3)
                        .size(12.5),
                );

                ui.add_space(16.0);
                section_heading(ui, "Profiles");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Export all profiles...").clicked() {
                        act = ModalAction::ExportAllProfiles;
                    }
                    if ui.button("Import profiles...").clicked() {
                        act = ModalAction::ImportProfiles;
                    }
                    if ui.button("Open data folder").clicked() {
                        let dir = crate::paths::data_dir();
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = open::that(&dir);
                    }
                });
                ui.label(
                    RichText::new(
                        "App triggers are not carried across, so an imported profile never steals another one's app.",
                    )
                    .color(INK_3)
                    .size(12.0),
                );
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_btn(ui, "Done").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
            ModalState::ColorCalibration {
                before_light,
                test_color,
                gain,
                note,
            } => {
                ui.label(
                    RichText::new(
                        "The LEDs are not color-balanced, so the color you ask for and the one you see differ. Pick a test color and drag until the board matches it — it updates live.",
                    )
                    .color(INK_3)
                    .size(12.5),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Test color").color(INK_2));
                    for &c in CAL_TEST_COLORS {
                        let selected = *test_color == c;
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                        ui.painter().rect_filled(r, CornerRadius::same(6), Color32::from_rgb(c[0], c[1], c[2]));
                        ui.painter().rect_stroke(
                            r,
                            CornerRadius::same(6),
                            Stroke::new(if selected { 2.0_f32 } else { 1.0_f32 }, if selected { ACCENT } else { BORDER_HI }),
                            egui::StrokeKind::Inside,
                        );
                        if resp.clicked() {
                            *test_color = c;
                            act = ModalAction::CalPush {
                                gain: *gain,
                                preview: *test_color,
                            };
                        }
                    }
                    if ui.color_edit_button_srgb(test_color).changed() {
                        act = ModalAction::CalPush {
                            gain: *gain,
                            preview: *test_color,
                        };
                    }
                });
                ui.add_space(10.0);
                for (idx, lbl) in [(0, "Red"), (1, "Green"), (2, "Blue")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([46.0, 20.0], egui::Label::new(RichText::new(lbl).color(INK_2)));
                        let resp = crate::ui::theme::accent_slider(
                            ui,
                            egui::Slider::new(&mut gain[idx], 0.05..=1.0)
                                .step_by(0.01)
                                .show_value(false),
                        );
                        ui.label(mono(format!("{:.2}", gain[idx]), 12.5).color(INK));
                        if resp.drag_stopped()
                            || (resp.changed() && !ui.input(|i| i.pointer.any_down()))
                        {
                            act = ModalAction::CalPush {
                                gain: *gain,
                                preview: *test_color,
                            };
                        }
                    });
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("Reset to defaults").clicked() {
                        *gain = crate::protocol::DEFAULT_LED_CHANNEL_GAIN;
                        *note = "reset".into();
                        act = ModalAction::CalReset;
                    }
                    ui.label(RichText::new(note.as_str()).color(INK_3));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if primary_btn(ui, "Save calibration").clicked() {
                            *note = "saved".into();
                            act = ModalAction::CalSave(*gain);
                        }
                        if ui.button("Close").clicked() {
                            act = ModalAction::CalClose(before_light.clone());
                        }
                    });
                });
            }
            ModalState::DeadZone { top_mm, bottom_mm } => {
                ui.columns(2, |cols| {
                    let ui = &mut cols[0];
                    ui.label(RichText::new("Press (trigger)").strong());
                    ui.horizontal(|ui| {
                        crate::ui::theme::accent_slider(ui, egui::Slider::new(top_mm, 0.0..=0.5).step_by(0.01).show_value(false));
                        ui.add(egui::DragValue::new(top_mm).range(0.0..=0.5).speed(0.005).fixed_decimals(2).suffix(" mm"));
                    });
                    ui.label(
                        RichText::new("At 0.00 mm, slight finger vibration can trigger a press.")
                            .color(if *top_mm <= 0.001 { WARN } else { INK_3 })
                            .size(12.0),
                    );

                    let ui = &mut cols[1];
                    ui.label(RichText::new("Lift (reset)").strong());
                    ui.horizontal(|ui| {
                        crate::ui::theme::accent_slider(ui, egui::Slider::new(bottom_mm, 0.0..=0.5).step_by(0.01).show_value(false));
                        ui.add(egui::DragValue::new(bottom_mm).range(0.0..=0.5).speed(0.005).fixed_decimals(2).suffix(" mm"));
                    });
                    ui.label(
                        RichText::new("At 0.00 mm, slight finger vibration can trigger a release.")
                            .color(if *bottom_mm <= 0.001 { WARN } else { INK_3 })
                            .size(12.0),
                    );
                });
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_btn(ui, "Apply").clicked() {
                        act = ModalAction::SaveDeadZone {
                            top_mm: *top_mm,
                            bottom_mm: *bottom_mm,
                        };
                    }
                    if ui.button("Cancel").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
            ModalState::DiagReport(rep) => {
                ui.label(
                    RichText::new(format!("Saved to {}", rep.path.display()))
                        .color(INK_3)
                        .size(12.0),
                );
                ui.add_space(8.0);
                subpanel_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} · {}:{} · protocol {}",
                            rep.registry_name, rep.vendor_id, rep.product_id, rep.protocol_version
                        ))
                        .strong()
                        .color(GOOD),
                    );
                    ui.label(
                        RichText::new(
                            "This contains only what the keyboard reports. No serial number, no profiles, no app rules.",
                        )
                        .color(INK_2)
                        .size(12.0),
                    );
                });
                if rep.write_probe.ran {
                    ui.add_space(6.0);
                    let msg = if let Some(ref err) = rep.write_probe.error {
                        format!("Write test failed: {err}")
                    } else if rep.write_probe.match_ok == Some(true) {
                        format!(
                            "Write test passed: wrote {:?} mm, read back {:?} mm (restored).",
                            rep.write_probe.wrote_mm.unwrap_or(0.0),
                            rep.write_probe.read_back_mm.unwrap_or(0.0)
                        )
                    } else {
                        format!(
                            "Write test mismatch: wrote {:?} mm, read back {:?} mm.",
                            rep.write_probe.wrote_mm.unwrap_or(0.0),
                            rep.write_probe.read_back_mm.unwrap_or(0.0)
                        )
                    };
                    ui.label(RichText::new(msg).color(if rep.write_probe.match_ok == Some(true) {
                        GOOD
                    } else {
                        WARN
                    }));
                }
                ui.add_space(8.0);
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    let mut read_only = rep.pretty_json.as_str();
                    ui.add(
                        egui::TextEdit::multiline(&mut read_only)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY),
                    );
                });
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_btn(ui, "Open a report on GitHub").clicked() {
                        let _ = open::that(&rep.issue_url);
                    }
                    if ui.button("Copy JSON").clicked() {
                        ui.ctx().copy_text(rep.pretty_json.clone());
                    }
                    if ui.button("Close").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
            ModalState::AskText {
                label,
                value,
                ok_label,
                purpose,
                ..
            } => {
                ui.label(RichText::new(label.as_str()).color(INK_2));
                let r = ui.add(egui::TextEdit::singleline(value).desired_width(340.0));
                if ui.ctx().memory(|m| m.focused().is_none()) {
                    r.request_focus();
                }
                let trimmed = value.trim();
                let validation = if trimmed.is_empty() {
                    Ok(())
                } else {
                    safe_profile_name(trimmed).map(|_| ())
                };
                if let Err(ref msg) = validation {
                    ui.add_space(4.0);
                    ui.label(RichText::new(msg).color(DANGER).size(12.0));
                } else {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("1-40 characters: letters, digits, spaces, - or _.")
                            .color(INK_3)
                            .size(11.5),
                    );
                }
                let valid = !trimmed.is_empty() && validation.is_ok();
                let enter =
                    valid && r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_btn_enabled(ui, valid, ok_label).clicked() || enter {
                        act = ModalAction::PromptSubmit {
                            purpose: purpose.clone(),
                            value: trimmed.to_string(),
                        };
                    }
                    if ui.button("Cancel").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
            ModalState::AskConfirm {
                body,
                ok_label,
                danger,
                purpose,
                ..
            } => {
                ui.label(RichText::new(body.as_str()).color(INK_2));
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let ok_clicked = if *danger {
                        danger_btn(ui, ok_label).clicked()
                    } else {
                        primary_btn(ui, ok_label).clicked()
                    };
                    if ok_clicked {
                        act = ModalAction::ConfirmAccept(purpose.clone());
                    }
                    if ui.button("Cancel").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
            ModalState::TypedConfirm {
                body,
                expected,
                input,
                ok_label,
                purpose,
                ..
            } => {
                ui.label(RichText::new(body.as_str()).color(INK_2));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!("Type {} to confirm:", expected))
                        .strong()
                        .color(INK),
                );
                let r = ui.add(egui::TextEdit::singleline(input).desired_width(260.0));
                if ui.ctx().memory(|m| m.focused().is_none()) {
                    r.request_focus();
                }
                let matches = input.trim() == expected.as_str();
                let enter =
                    matches && r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::theme::primary_btn_enabled(ui, matches, ok_label.as_str())
                        .clicked()
                        || enter
                    {
                        act = ModalAction::TypedConfirmAccept(purpose.clone());
                    }
                    if ui.button("Cancel").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
            ModalState::RestorePreview {
                path,
                backup_json,
                summary_lines,
                pending_count,
            } => {
                ui.label(
                    RichText::new(format!("File: {}", path.display()))
                        .color(INK_3)
                        .size(12.0),
                );
                ui.add_space(8.0);
                if *pending_count == 0 {
                    ui.label(
                        RichText::new("Keyboard already matches this backup. No changes needed.")
                            .color(GOOD)
                            .size(12.5),
                    );
                    ui.add_space(6.0);
                }
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for line in summary_lines {
                        ui.label(RichText::new(line.as_str()).color(INK_2).monospace().size(12.0));
                    }
                });
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if *pending_count > 0 && danger_btn(ui, "Apply restore").clicked() {
                        act = ModalAction::ApplyBackupRestore(path.clone(), backup_json.clone());
                    }
                    if ui.button("Close").clicked() {
                        act = ModalAction::Close;
                    }
                });
            }
        });

    act
}
