use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::profile::PerformanceSettings;
use crate::ui::keyboard::{
    build_layout, draw_board_with_selbar, populated_indices, BoardMode, FULL_TRAVEL_MM,
};
use crate::ui::state::{PerfDraft, PerfSubtab, SharedViewRefs, TravelGaugeState};
use crate::ui::tabs::TabAction;
use crate::ui::theme::{
    accent_slider, danger_btn, mono, panel_frame, primary_btn, toggle_switch, ACCENT, BG, BORDER,
    BORDER_HI, CYAN, GOOD, INK, INK_2, INK_3, NESTED_BG, ON_ACCENT, PANEL_BG,
};

const MM_MIN: f32 = 0.05;
const MM_MAX: f32 = 3.40;
const DIAGRAM_W: f32 = 290.0;

/// Millimetre input: slider, then 0.1 / 0.05 steps around a drag-value.
fn mm_control(ui: &mut egui::Ui, val: &mut f32) {
    let step = |val: &mut f32, by: f32| {
        *val = ((*val + by).clamp(MM_MIN, MM_MAX) * 100.0).round() / 100.0;
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        // Room left for the four step buttons and the value box.
        ui.spacing_mut().slider_width = (ui.available_width() - 236.0).clamp(70.0, 360.0);
        accent_slider(
            ui,
            egui::Slider::new(val, MM_MIN..=MM_MAX)
                .step_by(0.05)
                .show_value(false),
        );
        for (label, by) in [("-.1", -0.1), ("-.05", -0.05)] {
            if ui
                .add_sized([36.0, 28.0], egui::Button::new(mono(label, 11.0)))
                .clicked()
            {
                step(val, by);
            }
        }
        ui.add_sized(
            [68.0, 28.0],
            egui::DragValue::new(val)
                .range(MM_MIN..=MM_MAX)
                .speed(0.01)
                .fixed_decimals(2)
                .suffix(" mm"),
        );
        for (label, by) in [("+.05", 0.05), ("+.1", 0.1)] {
            if ui
                .add_sized([36.0, 28.0], egui::Button::new(mono(label, 11.0)))
                .clicked()
            {
                step(val, by);
            }
        }
    });
}

/// Vertical arrow with a flat tail, `from` -> `to`.
fn travel_arrow(p: &egui::Painter, x: f32, from: f32, to: f32, color: Color32) {
    let dir = if to >= from { 1.0 } else { -1.0 };
    let head = (to - from).abs().min(7.0);
    let stroke = Stroke::new(3.0_f32, color);
    p.line_segment([Pos2::new(x, from), Pos2::new(x, to - dir * head)], stroke);
    p.line_segment(
        [Pos2::new(x - 6.0, from), Pos2::new(x + 6.0, from)],
        Stroke::new(1.5_f32, color),
    );
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(x, to),
            Pos2::new(x - 5.0, to - dir * head),
            Pos2::new(x + 5.0, to - dir * head),
        ],
        color,
        Stroke::NONE,
    ));
}

fn dashed_h(p: &egui::Painter, left: f32, right: f32, y: f32, color: Color32) {
    p.extend(egui::Shape::dashed_line(
        &[Pos2::new(left, y), Pos2::new(right, y)],
        Stroke::new(1.5_f32, color),
        5.0,
        3.0,
    ));
}

/// Cross-section of the switch: depth grows downwards.
fn draw_switch_travel(
    ui: &mut egui::Ui,
    focus_mm: Option<f32>,
    pressed: bool,
    draft: &PerfDraft,
    gauge: &TravelGaugeState,
    dead_top: f32,
    dead_bottom: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(DIAGRAM_W, 330.0), Sense::hover());
    let p = ui.painter_at(rect);
    let radius = CornerRadius::same(6);
    p.rect_filled(rect, radius, BG);
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );

    // The switch's travel column, with a ruler to its left and labels to its right.
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 40.0, rect.top() + 14.0),
        Pos2::new(rect.left() + 160.0, rect.bottom() - 14.0),
    );
    let label_x = track.right() + 10.0;
    let y_of = |mm: f32| track.top() + (mm / FULL_TRAVEL_MM).clamp(0.0, 1.0) * track.height();
    p.rect_filled(track, CornerRadius::same(4), PANEL_BG);

    for half in 0..=7 {
        let mm = half as f32 * 0.5;
        let y = y_of(mm);
        p.line_segment(
            [Pos2::new(track.left() - 5.0, y), Pos2::new(track.left(), y)],
            Stroke::new(1.0_f32, BORDER_HI),
        );
        p.text(
            Pos2::new(track.left() - 8.0, y),
            Align2::RIGHT_CENTER,
            format!("{mm:.1}"),
            FontId::monospace(9.0),
            INK_3,
        );
    }

    // Live travel
    if let Some(mm) = focus_mm.filter(|&mm| mm > 0.0) {
        let color = if pressed { GOOD } else { CYAN };
        let fill = Rect::from_min_max(track.min, Pos2::new(track.right(), y_of(mm)));
        p.rect_filled(fill, CornerRadius::same(4), color.gamma_multiply(0.22));
        p.line_segment(
            [fill.left_bottom(), fill.right_bottom()],
            Stroke::new(2.0_f32, color),
        );
    }

    // Dead zones
    for (mm, zone, name) in [
        (
            dead_top,
            Rect::from_min_max(track.min, Pos2::new(track.right(), y_of(dead_top))),
            "TOP DEADZONE",
        ),
        (
            dead_bottom,
            Rect::from_min_max(
                Pos2::new(track.left(), y_of(FULL_TRAVEL_MM - dead_bottom)),
                track.max,
            ),
            "BOTTOM DEADZONE",
        ),
    ] {
        let hatch = p.with_clip_rect(zone.intersect(rect));
        hatch.rect_filled(zone, CornerRadius::ZERO, NESTED_BG);
        let mut x = zone.left() - zone.height();
        while x < zone.right() {
            hatch.line_segment(
                [
                    Pos2::new(x, zone.bottom()),
                    Pos2::new(x + zone.height(), zone.top()),
                ],
                Stroke::new(1.0_f32, BORDER_HI),
            );
            x += 7.0;
        }
        // Keep the label inside the diagram even when the zone is very thin.
        let y = zone
            .center()
            .y
            .clamp(rect.top() + 14.0, rect.bottom() - 14.0);
        p.text(
            Pos2::new(label_x, y),
            Align2::LEFT_CENTER,
            format!("{name} {mm:.2}"),
            FontId::monospace(9.0),
            INK_3,
        );
    }

    // Static actuation point
    let act_y = y_of(draft.act_mm);
    p.line_segment(
        [
            Pos2::new(track.left() - 4.0, act_y),
            Pos2::new(track.right() + 6.0, act_y),
        ],
        Stroke::new(2.0_f32, ACCENT),
    );
    let act_label_y = act_y.clamp(rect.top() + 30.0, rect.bottom() - 30.0);
    p.text(
        Pos2::new(label_x, act_label_y),
        Align2::LEFT_CENTER,
        format!("ACTUATION {:.2}", draft.act_mm),
        FontId::monospace(10.5),
        ACCENT,
    );

    // Rapid trigger distances, measured from the actuation point
    if draft.rt_enabled {
        let press_x = track.left() + track.width() * 0.33;
        let release_x = track.left() + track.width() * 0.67;
        travel_arrow(
            &p,
            press_x,
            act_y,
            y_of(draft.act_mm + draft.rt_press_mm),
            GOOD,
        );
        travel_arrow(
            &p,
            release_x,
            act_y,
            y_of(draft.act_mm - draft.rt_release_mm),
            CYAN,
        );

        // Below the actuation label, or above it near the bottom.
        let legend_y = if act_label_y + 32.0 <= rect.bottom() - 30.0 {
            act_label_y + 18.0
        } else {
            act_label_y - 32.0
        };
        for (i, (text, color)) in [
            (format!("\u{2193} PRESS   {:.2}", draft.rt_press_mm), GOOD),
            (format!("\u{2191} RELEASE {:.2}", draft.rt_release_mm), CYAN),
        ]
        .into_iter()
        .enumerate()
        {
            p.text(
                Pos2::new(label_x, legend_y + i as f32 * 14.0),
                Align2::LEFT_CENTER,
                text,
                FontId::monospace(10.0),
                color,
            );
        }

        // Where the key will next change state, from the live gauge
        if let Some(mm) = focus_mm {
            if pressed {
                let y = y_of((gauge.deepest - draft.rt_release_mm).max(0.0));
                dashed_h(&p, track.left(), track.right(), y, CYAN);
            } else if mm >= draft.act_mm {
                let y = y_of(gauge.shallowest + draft.rt_press_mm);
                dashed_h(&p, track.left(), track.right(), y, GOOD);
            }
        }
    }
}

/// The diagram plus its live readout and trace.
fn draw_travel_gauge(
    ui: &mut egui::Ui,
    focus_mm: Option<f32>,
    trace: &[f32],
    draft: &PerfDraft,
    gauge: &mut TravelGaugeState,
    dead_top: f32,
    dead_bottom: f32,
) {
    let pressed = if let Some(mm) = focus_mm {
        gauge.step(
            mm,
            draft.act_mm,
            draft.rt_enabled,
            draft.rt_press_mm,
            draft.rt_release_mm,
        )
    } else {
        gauge.is_pressed()
    };

    draw_switch_travel(ui, focus_mm, pressed, draft, gauge, dead_top, dead_bottom);

    ui.horizontal(|ui| {
        let (pill_bg, pill_fg) = if pressed {
            (ACCENT, ON_ACCENT)
        } else {
            (NESTED_BG, INK_3)
        };
        egui::Frame::new()
            .fill(pill_bg)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.label(mono(if pressed { "PRESSED" } else { "  idle " }, 11.0).color(pill_fg));
            });
        let readout = focus_mm.map_or_else(|| "-.-- mm".to_owned(), |mm| format!("{mm:.2} mm"));
        ui.label(mono(readout, 18.0).color(INK));
    });

    // Live trace
    let (tr_rect, _) = ui.allocate_exact_size(Vec2::new(DIAGRAM_W, 56.0), Sense::hover());
    let tp = ui.painter_at(tr_rect);
    tp.rect_filled(tr_rect, CornerRadius::same(6), BG);
    tp.rect_stroke(
        tr_rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );
    if trace.len() >= 2 {
        let n = trace.len();
        let pts: Vec<Pos2> = trace
            .iter()
            .enumerate()
            .map(|(i, &mm)| {
                Pos2::new(
                    tr_rect.left() + (i as f32 / (n - 1) as f32) * tr_rect.width(),
                    tr_rect.top() + (mm / FULL_TRAVEL_MM).clamp(0.0, 1.0) * tr_rect.height(),
                )
            })
            .collect();
        tp.add(egui::Shape::line(pts, Stroke::new(1.5_f32, CYAN)));
    } else {
        tp.text(
            tr_rect.center(),
            Align2::CENTER_CENTER,
            "click a key, then press it",
            FontId::proportional(11.0),
            INK_3,
        );
    }
}

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    subtab: &mut PerfSubtab,
    draft: &mut PerfDraft,
    gauge: &mut TravelGaugeState,
    gauge_key: &mut Option<usize>,
    actions: &mut Vec<TabAction>,
) {
    let cols_cnt = shared.config.map(|c| c.cols).unwrap_or(15);
    let rows_cnt = shared.config.map(|c| c.rows).unwrap_or(5);
    let pop = shared.config.map(|c| c.populated.as_slice()).unwrap_or(&[]);

    let mut new_focus: Option<usize> = None;
    draw_board_with_selbar(
        ui,
        BoardMode::Perf,
        shared.config,
        shared.edit_doc,
        Some(shared.snapshot),
        shared.sel,
        *shared.layer,
        false,
        true,
        &mut new_focus,
    );

    if let Some(k) = new_focus {
        if *gauge_key != Some(k) {
            *gauge_key = Some(k);
            gauge.reset();
            let r = k / cols_cnt;
            let c = k % cols_cnt;
            actions.push(TabAction::FocusKey(Some((r, c))));
            if !draft.dirty {
                if let Some(prof) = shared.edit_doc {
                    draft.sync_from_profile(prof, Some(k), cols_cnt);
                }
            }
        }
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        for (st, title) in [
            (PerfSubtab::Travel, "Travel"),
            (PerfSubtab::Calibration, "Calibration"),
            (PerfSubtab::Performance, "Performance"),
        ] {
            if crate::ui::theme::segment_btn(ui, title, *subtab == st).clicked() {
                *subtab = st;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let sel_hint = if shared.sel.is_empty() {
                "No keys selected — changes apply to all keys".to_string()
            } else {
                format!("{} key(s) selected", shared.sel.len())
            };
            ui.label(RichText::new(sel_hint).color(INK_3).size(12.0));
        });
    });

    ui.add_space(10.0);
    panel_frame().show(ui, |ui| match *subtab {
        PerfSubtab::Travel => {
            // Dead zones shown in the diagram: the profile's, else the board's.
            let perf = shared.edit_doc.and_then(|p| p.performance.as_ref());
            let board = shared.config.and_then(|c| c.dead_band.as_ref());
            let dead_top = perf
                .and_then(|p| p.dead_band_top)
                .or_else(|| board.map(|b| b.top_mm))
                .unwrap_or(0.0);
            let dead_bottom = perf
                .and_then(|p| p.dead_band_bottom)
                .or_else(|| board.map(|b| b.bottom_mm))
                .unwrap_or(0.0);

            let (focus_mm, trace) = match (shared.snapshot.focus.as_ref(), *gauge_key) {
                (Some(f), Some(gk)) if f.row * cols_cnt + f.col == gk => {
                    (Some(f.mm), f.trace.as_slice())
                }
                _ => (None, &[][..]),
            };

            let prev_act = draft.act_mm;
            let prev_rt_on = draft.rt_enabled;
            let prev_rt_p = draft.rt_press_mm;
            let prev_rt_r = draft.rt_release_mm;

            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(DIAGRAM_W);
                    crate::ui::theme::section_heading(ui, "Switch travel");
                    draw_travel_gauge(ui, focus_mm, trace, draft, gauge, dead_top, dead_bottom);
                });
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    crate::ui::theme::section_heading(ui, "Actuation point");
                    ui.label(
                        RichText::new("Depth at which the key triggers. Lower is faster but more sensitive.")
                            .color(INK_3)
                            .size(12.0),
                    );
                    mm_control(ui, &mut draft.act_mm);

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        crate::ui::theme::section_heading(ui, "Rapid Trigger");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if toggle_switch(ui, &mut draft.rt_enabled).changed() {
                                gauge.reset();
                            }
                        });
                    });
                    ui.add_enabled_ui(draft.rt_enabled, |ui| {
                        ui.label(
                            RichText::new("Press sensitivity: downward travel to re-trigger.")
                                .color(GOOD)
                                .size(12.0),
                        );
                        mm_control(ui, &mut draft.rt_press_mm);
                        ui.label(
                            RichText::new("Release sensitivity: upward travel to reset.")
                                .color(CYAN)
                                .size(12.0),
                        );
                        mm_control(ui, &mut draft.rt_release_mm);
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            crate::ui::theme::section_heading(ui, "Dead zones");
                            ui.label(
                                mono(format!("top {dead_top:.2}  bottom {dead_bottom:.2} mm"), 12.0)
                                    .color(INK_2),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Edit...").clicked() {
                                actions.push(TabAction::OpenDeadZoneModal);
                            }
                        });
                    });

                    if (draft.act_mm - prev_act).abs() > 1e-4
                        || draft.rt_enabled != prev_rt_on
                        || (draft.rt_press_mm - prev_rt_p).abs() > 1e-4
                        || (draft.rt_release_mm - prev_rt_r).abs() > 1e-4
                    {
                        draft.dirty = true;
                    }

                    ui.add_space(12.0);
                    let suffix = if draft.dirty { " *" } else { "" };
                    let apply_lbl = if shared.sel.is_empty() {
                        format!("Apply to all keys{suffix}")
                    } else {
                        format!("Apply to {} selected key(s){suffix}", shared.sel.len())
                    };
                    if primary_btn(ui, &apply_lbl).clicked() {
                        draft.dirty = false;
                        let indices: Vec<usize> = if shared.sel.is_empty() {
                            let (layout, _) = build_layout(rows_cnt, cols_cnt, pop);
                            populated_indices(&layout, cols_cnt, pop)
                                .into_iter()
                                .collect()
                        } else {
                            shared.sel.iter().copied().collect()
                        };
                        let keys = indices
                            .into_iter()
                            .map(|i| (i / cols_cnt, i % cols_cnt))
                            .collect();
                        gauge.reset();
                        actions.push(TabAction::ApplyActuationAndRt {
                            keys,
                            act_mm: draft.act_mm,
                            rt_enabled: draft.rt_enabled,
                            rt_press_mm: draft.rt_press_mm,
                            rt_release_mm: draft.rt_release_mm,
                        });
                    }
                });
            });
        }
        PerfSubtab::Calibration => {
            crate::ui::theme::section_heading(ui, "Calibration");
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Calibration teaches the keyboard the travel range of every switch. It is the one operation that can genuinely degrade a Hall-effect board if interrupted, so it is behind a typed confirmation. Only run it if keys read the wrong depth.",
                )
                .color(INK_3)
                .size(12.5),
            );
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if danger_btn(ui, "Start calibration").clicked() {
                    actions.push(TabAction::RequestCalibrationStart);
                }
                if ui
                    .add_sized([150.0, 32.0], egui::Button::new("Finish calibration"))
                    .clicked()
                {
                    actions.push(TabAction::CalibrationFinish);
                }
            });
            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "Between the two, press every key fully down and let it return, so the firmware sees each switch's range.",
                )
                .color(INK_3)
                .size(12.5),
            );
            ui.add_space(14.0);
            ui.label(
                RichText::new(format!(
                    "Calibrated keys: {} / {}",
                    shared.snapshot.calibrated, shared.snapshot.total
                ))
                .color(INK_2),
            );
        }
        PerfSubtab::Performance => {
            let mut changed = false;
            ui.columns(2, |cols| {
                let items: [(&str, &str, &mut bool); 6] = [
                    (
                        "Swap WASD and arrows",
                        "Exchanges WASD with the arrow keys.",
                        &mut draft.wasd_switch,
                    ),
                    (
                        "Mac mode",
                        "Switches the default layer to Mac Base.",
                        &mut draft.mac_switch,
                    ),
                    (
                        "Win lock",
                        "Disables the Windows key.",
                        &mut draft.win_lock,
                    ),
                    (
                        "6-key rollover",
                        "Switches from N-key rollover to 6-key rollover for BIOS or legacy compatibility.",
                        &mut draft.nkro_switch,
                    ),
                    (
                        "False touch prevention",
                        "Filters desk vibration and up to 0.1 mm of switch tolerance by optimizing bottom-out detection.",
                        &mut draft.bottom_optimize,
                    ),
                    (
                        "RGB area flag",
                        "Toggles the controller's RGB zone mode flag.",
                        &mut draft.rgb_area,
                    ),
                ];
                for (idx, (title, desc, flag)) in items.into_iter().enumerate() {
                    let col_ui = &mut cols[idx % 2];
                    col_ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width((ui.available_width() - 60.0).max(120.0));
                            ui.label(RichText::new(title).strong().color(INK));
                            ui.label(RichText::new(desc).color(INK_3).size(12.0));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if toggle_switch(ui, flag).changed() {
                                changed = true;
                            }
                        });
                    });
                    col_ui.add_space(12.0);
                }
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label("Game mode");
                let mut gm = draft.game_mode as i32;
                if ui.add(egui::DragValue::new(&mut gm).range(0..=255)).changed() {
                    draft.game_mode = gm as u8;
                    changed = true;
                }
                if changed {
                    draft.switches_dirty = true;
                }
                let apply_lbl = if draft.switches_dirty {
                    "Apply to profile *"
                } else {
                    "Apply to profile"
                };
                if primary_btn(ui, apply_lbl).clicked() {
                    draft.switches_dirty = false;
                    let cur = shared
                        .edit_doc
                        .and_then(|p| p.performance.clone())
                        .unwrap_or_default();
                    actions.push(TabAction::PatchPerformance(PerformanceSettings {
                        wasd_switch: Some(u8::from(draft.wasd_switch)),
                        mac_switch: Some(u8::from(draft.mac_switch)),
                        win_lock: Some(u8::from(draft.win_lock)),
                        nkro_switch: Some(u8::from(draft.nkro_switch)),
                        bottom_optimize: Some(u8::from(draft.bottom_optimize)),
                        rgb_area: Some(u8::from(draft.rgb_area)),
                        game_mode: Some(draft.game_mode),
                        dead_band_top: cur.dead_band_top,
                        dead_band_bottom: cur.dead_band_bottom,
                    }));
                }
            });
        }
    });
}
