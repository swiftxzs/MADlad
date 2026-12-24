use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};

use crate::features::LightInfo;
use crate::protocol::{effect_meta, BRIGHTNESS_MAX, DEFAULT_EFFECT_SPEED, EFFECTS};
use crate::ui::keyboard::{build_layout, draw_board_with_selbar, populated_indices, BoardMode};
use crate::ui::state::{LightingDraft, SharedViewRefs};
use crate::ui::tabs::TabAction;
use crate::ui::theme::{panel_frame, primary_btn, ACCENT, INK_2, INK_3, WARN};

const SWATCHES: &[[u8; 3]] = &[
    [0xe9, 0x1e, 0x8c],
    [0xef, 0x4d, 0x92],
    [0xf4, 0x69, 0x5f],
    [0xf5, 0x7c, 0x1f],
    [0xf0, 0xa5, 0x1e],
    [0xf5, 0xd0, 0x20],
    [0xa8, 0xd0, 0x30],
    [0x22, 0xa0, 0x4a],
    [0x2f, 0x7f, 0xe0],
    [0x7c, 0x4d, 0xd0],
];

fn parse_hex_rgb(s: &str) -> Option<[u8; 3]> {
    let trimmed = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if trimmed.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
    let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
    let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
    Some([r, g, b])
}

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    draft: &mut LightingDraft,
    actions: &mut Vec<TabAction>,
) {
    let per_key = draft.effect == 1;
    let mut dummy_focus = None;
    draw_board_with_selbar(
        ui,
        BoardMode::Light,
        shared.config,
        shared.edit_doc,
        Some(shared.snapshot),
        shared.sel,
        *shared.layer,
        !per_key,
        true,
        &mut dummy_focus,
    );

    if !per_key {
        ui.label(
            RichText::new("Per-key colors apply only in 1. Customization.")
                .color(INK_3)
                .size(12.0),
        );
    }

    ui.add_space(12.0);
    let cur = effect_meta(draft.effect);
    let use_col = cur.map(|m| m.uses_color).unwrap_or(true);
    let use_spd = cur.map(|m| m.animated).unwrap_or(false);
    let cur_name = cur
        .map(|m| m.name.to_string())
        .unwrap_or_else(|| format!("effect {}", draft.effect));

    let make_light = |d: &LightingDraft| LightInfo {
        effect: d.effect,
        speed: if d.speed >= 1 {
            d.speed
        } else {
            DEFAULT_EFFECT_SPEED
        },
        r: d.r,
        g: d.g,
        b: d.b,
        brightness: d.brightness.min(BRIGHTNESS_MAX),
    };

    panel_frame().show(ui, |ui| {
        ui.columns(2, |cols| {
            // Left column: modes, effect #, brightness, speed, save, calibration
            let ui = &mut cols[0];
            crate::ui::theme::section_heading(ui, "Mode");
            ui.add_space(6.0);

            let eff_btn_w = ((ui.available_width() - 12.0) / 3.0).clamp(90.0, 175.0);
            egui::Grid::new("lighting_effects_grid")
                .num_columns(3)
                .spacing([6.0, 6.0])
                .show(ui, |ui| {
                    for (idx, eff) in EFFECTS.iter().enumerate() {
                        let on = draft.effect == eff.id;
                        let btn = egui::Button::new(
                            RichText::new(format!("{}. {}", eff.id, eff.name))
                                .size(11.5)
                                .color(if on { crate::ui::theme::ON_ACCENT } else { INK_2 }),
                        )
                        .truncate()
                        .fill(if on { ACCENT } else { crate::ui::theme::NESTED_BG })
                        .min_size(Vec2::new(eff_btn_w, 30.0));
                        let tip = format!(
                            "{}. {}{}{}",
                            eff.id,
                            eff.name,
                            if eff.uses_color {
                                " · uses color"
                            } else {
                                " · generates its own colors"
                            },
                            if eff.animated {
                                " · animated"
                            } else {
                                " · static"
                            }
                        );
                        if ui.add(btn).on_hover_text(tip).clicked() {
                            draft.effect = eff.id;
                            draft.effect_num_str = eff.id.to_string();
                            actions.push(TabAction::PatchLight(make_light(draft)));
                        }
                        if idx % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Effect #").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut draft.effect_num_str)
                        .desired_width(60.0),
                );
                if ui.button("Set").clicked() {
                    if let Ok(n) = draft.effect_num_str.trim().parse::<u8>() {
                        draft.effect = n;
                        actions.push(TabAction::PatchLight(make_light(draft)));
                    } else {
                        actions.push(TabAction::Toast("Invalid effect number (0-255)".into(), true));
                    }
                }
            });
            let meta_desc = if cur.is_some() {
                format!(
                    "{} — {}, {}.",
                    cur_name,
                    if use_col {
                        "uses the color on the right"
                    } else {
                        "generates its own colors (color picker ignored)"
                    },
                    if use_spd { "animated" } else { "static (no speed)" }
                )
            } else {
                "Unknown effect number.".to_string()
            };
            ui.label(RichText::new(meta_desc).color(INK_3).size(12.0));

            ui.add_space(14.0);
            let high_brightness = draft.brightness > ((BRIGHTNESS_MAX as f32) * 0.60).round() as u8;
            ui.label(
                RichText::new("Above 60%, the board may draw enough power to become unstable.")
                    .color(if high_brightness { WARN } else { INK_3 })
                    .size(12.0),
            );
            ui.horizontal(|ui| {
                ui.label(RichText::new("Brightness").strong());
                let mut b_i32 = draft.brightness as i32;
                let resp = crate::ui::theme::accent_slider(ui, egui::Slider::new(&mut b_i32, 0..=BRIGHTNESS_MAX as i32)
                        .show_value(false),
                );
                draft.brightness = b_i32 as u8;
                let pct = ((draft.brightness as f32 / BRIGHTNESS_MAX as f32) * 100.0).round() as u32;
                ui.label(format!("{pct}%"));
                if resp.drag_stopped() || (resp.changed() && !ui.input(|i| i.pointer.any_down())) {
                    actions.push(TabAction::PatchLight(make_light(draft)));
                }
            });

            ui.add_enabled_ui(use_spd, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Speed").strong());
                    let mut s_i32 = (draft.speed.max(1)) as i32;
                    let resp = crate::ui::theme::accent_slider(ui, egui::Slider::new(&mut s_i32, 1..=255).show_value(false));
                    draft.speed = s_i32 as u8;
                    ui.label(format!("{}", draft.speed));
                    if resp.drag_stopped()
                        || (resp.changed() && !ui.input(|i| i.pointer.any_down()))
                    {
                        actions.push(TabAction::PatchLight(make_light(draft)));
                    }
                });
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Save").strong());
                if primary_btn(ui, "Save to keyboard").clicked() {
                    actions.push(TabAction::SaveLightingFlash);
                }
                ui.label(RichText::new("stores the current lighting in flash").color(INK_3).size(12.0));
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Colors off?").strong());
                if ui.button("Color calibration...").clicked() {
                    actions.push(TabAction::OpenColorCalibration);
                }
                ui.label(RichText::new("correct the LEDs' color balance").color(INK_3).size(12.0));
            });

            // Right column: Swatches + custom color picker
            let ui = &mut cols[1];
            ui.add_enabled_ui(use_col, |ui| {
                crate::ui::theme::section_heading(ui, "Swatches");
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for &sw in SWATCHES {
                        let c = Color32::from_rgb(sw[0], sw[1], sw[2]);
                        let sense = if use_col {
                            egui::Sense::click()
                        } else {
                            egui::Sense::hover()
                        };
                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), sense);
                        let fill = if use_col { c } else { c.gamma_multiply(0.35) };
                        ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
                        let selected_sw =
                            use_col && [draft.r, draft.g, draft.b] == sw;
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(7),
                            Stroke::new(
                                if selected_sw { 2.0_f32 } else { 1.0_f32 },
                                if selected_sw {
                                    ACCENT
                                } else {
                                    crate::ui::theme::BORDER_HI
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        if use_col && resp.clicked() {
                            draft.r = sw[0];
                            draft.g = sw[1];
                            draft.b = sw[2];
                            draft.dirty = true;
                            draft.update_hex_from_rgb();
                        }
                    }
                });

                ui.add_space(14.0);
                crate::ui::theme::section_heading(ui, "Custom Color");
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label("Hex");
                    if ui
                        .add(egui::TextEdit::singleline(&mut draft.hex_str).desired_width(95.0))
                        .changed()
                    {
                        if let Some([r, g, b]) = parse_hex_rgb(&draft.hex_str) {
                            draft.r = r;
                            draft.g = g;
                            draft.b = b;
                            draft.dirty = true;
                        }
                    }
                    let mut rgb_u8 = [draft.r, draft.g, draft.b];
                    if ui.color_edit_button_srgb(&mut rgb_u8).changed() {
                        draft.r = rgb_u8[0];
                        draft.g = rgb_u8[1];
                        draft.b = rgb_u8[2];
                        draft.dirty = true;
                        draft.update_hex_from_rgb();
                    }
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let mut rgb_changed = false;
                    for (lbl, ch) in [("R", &mut draft.r), ("G", &mut draft.g), ("B", &mut draft.b)] {
                        ui.label(lbl);
                        let mut v = *ch as i32;
                        if ui.add(egui::DragValue::new(&mut v).range(0..=255)).changed() {
                            *ch = v as u8;
                            rgb_changed = true;
                        }
                    }
                    if rgb_changed {
                        draft.dirty = true;
                        draft.update_hex_from_rgb();
                    }
                });

                ui.add_space(10.0);
                let mut hsva = egui::ecolor::Hsva::from_srgb([draft.r, draft.g, draft.b]);
                if egui::color_picker::color_picker_hsva_2d(
                    ui,
                    &mut hsva,
                    egui::color_picker::Alpha::Opaque,
                ) {
                    let srgb = hsva.to_srgb();
                    draft.r = srgb[0];
                    draft.g = srgb[1];
                    draft.b = srgb[2];
                    draft.dirty = true;
                    draft.update_hex_from_rgb();
                }
            });

            ui.add_space(10.0);
            let suffix = if draft.dirty { " *" } else { "" };
            let apply_label = if !use_col {
                "Color not used by this effect".to_string()
            } else if per_key {
                if shared.sel.is_empty() {
                    format!("Apply to all keys{suffix}")
                } else {
                    format!("Apply to {} selected key(s){suffix}", shared.sel.len())
                }
            } else {
                format!("Apply color to {cur_name}{suffix}")
            };

            let apply_btn = ui.add_enabled(
                use_col,
                egui::Button::new(
                    RichText::new(apply_label)
                        .font(crate::ui::theme::heading_font(13.0))
                        .color(crate::ui::theme::ON_ACCENT),
                )
                .fill(ACCENT)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(crate::ui::theme::RADIUS_CONTROL))
                .min_size(Vec2::new(ui.available_width(), 34.0)),
            );
            if apply_btn.clicked() {
                draft.dirty = false;
                let rgb = [draft.r, draft.g, draft.b];
                if per_key {
                    let cols_cnt = shared.config.map(|c| c.cols).unwrap_or(15);
                    let rows_cnt = shared.config.map(|c| c.rows).unwrap_or(5);
                    let pop = shared.config.map(|c| c.populated.as_slice()).unwrap_or(&[]);
                    let keys: Vec<usize> = if shared.sel.is_empty() {
                        let (layout, _) = build_layout(rows_cnt, cols_cnt, pop);
                        populated_indices(&layout, cols_cnt, pop)
                            .into_iter()
                            .collect()
                    } else {
                        shared.sel.iter().copied().collect()
                    };
                    let mut li = make_light(draft);
                    li.effect = 1;
                    actions.push(TabAction::ApplyKeyColors { keys, rgb, light: li });
                } else {
                    actions.push(TabAction::PatchLight(make_light(draft)));
                }
            }

            ui.add_space(6.0);
            let help_txt = if !use_col {
                format!("{cur_name} generates its own colors. Pick 1. Customization to color keys individually.")
            } else if per_key {
                "Per-key mode is on, so these colors are what you see.".to_string()
            } else {
                format!("Sets the color {cur_name} runs in.")
            };
            ui.label(RichText::new(help_txt).color(INK_3).size(12.0));
        });
    });
}
