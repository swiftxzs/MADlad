use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};
use std::collections::BTreeSet;

use crate::features::{AdvancedKey, Dks, DksAction, TapDance};
use crate::keycodes::{cap_legend, kc_name};
use crate::protocol::AdvancedKeyMode;
use crate::ui::keyboard::{draw_board, BoardMode};
use crate::ui::picker::draw_100_picker;
use crate::ui::state::{AdvEdit, AdvSlotPick, AdvSubtab, SharedViewRefs};
use crate::ui::tabs::TabAction;
use crate::ui::theme::{
    danger_btn, panel_frame, primary_btn, subpanel_frame, toggle_switch, ACCENT, BORDER, INK,
    INK_2, INK_3,
};

fn key_box_btn(ui: &mut egui::Ui, label: &str, picking: bool) -> egui::Response {
    let border = if picking {
        Stroke::new(2.0_f32, ACCENT)
    } else {
        Stroke::new(1.0_f32, BORDER)
    };
    ui.add(
        egui::Button::new(RichText::new(label).color(INK))
            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
            .stroke(border)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::splat(52.0)),
    )
}

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    subtab: &mut AdvSubtab,
    adv_edit: &mut Option<AdvEdit>,
    adv_slot: &mut Option<AdvSlotPick>,
    actions: &mut Vec<TabAction>,
) {
    let cols_cnt = shared.config.map(|c| c.cols).unwrap_or(15);

    let aks: Vec<&AdvancedKey> = shared
        .edit_doc
        .and_then(|p| p.advanced_keys.as_ref())
        .map(|v| v.iter().filter(|a| a.is_active()).collect())
        .unwrap_or_default();
    let tds: Vec<&TapDance> = shared
        .edit_doc
        .and_then(|p| p.tap_dance.as_ref())
        .map(|v| v.iter().filter(|t| t.is_active()).collect())
        .unwrap_or_default();
    let dkss: Vec<&Dks> = shared
        .edit_doc
        .and_then(|p| p.dks.as_ref())
        .map(|v| v.iter().filter(|d| !d.is_empty()).collect())
        .unwrap_or_default();
    let total_bound = aks.len() + tds.len() + dkss.len();

    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(format!(
                "Each profile can hold up to 20 advanced keys. Currently bound: {total_bound}/20"
            ))
            .color(INK_3)
            .size(12.5),
        );
    });
    ui.add_space(8.0);

    let avail = ui.available_width();
    let unit_px = ((avail - 32.0) / 16.6).clamp(32.0, 54.0);
    let mut clicked_board_key = None;
    ui.vertical_centered(|ui| {
        let res = draw_board(
            ui,
            BoardMode::Adv,
            shared.config,
            shared.edit_doc,
            Some(shared.snapshot),
            shared.sel,
            *shared.layer,
            false,
            unit_px,
        );
        clicked_board_key = res.clicked_key;
    });

    if let Some(k) = clicked_board_key {
        let r = (k / cols_cnt) as u8;
        let c = (k % cols_cnt) as u8;
        let cur_layer = *shared.layer;
        let kc = shared
            .config
            .and_then(|cfg| cfg.layers.get(cur_layer).or_else(|| cfg.layers.first()))
            .and_then(|rows| rows.get(r as usize))
            .and_then(|row| row.get(c as usize))
            .map(|cell| cell.kc)
            .unwrap_or(0);

        let handled = match (adv_edit.as_mut(), adv_slot.as_ref()) {
            (Some(AdvEdit::Rs { k1, .. }), Some(AdvSlotPick::Key1)) => {
                *k1 = Some((r, c, kc));
                true
            }
            (Some(AdvEdit::Rs { k1: _, k2, .. }), Some(AdvSlotPick::Key2)) => {
                *k2 = Some((r, c, kc));
                true
            }
            (Some(AdvEdit::Socd { k1, .. }), Some(AdvSlotPick::Key1)) => {
                *k1 = Some((r, c, kc));
                true
            }
            (Some(AdvEdit::Socd { k2, .. }), Some(AdvSlotPick::Key2)) => {
                *k2 = Some((r, c, kc));
                true
            }
            _ => false,
        };
        if handled {
            *adv_slot = None;
        } else {
            shared.sel.clear();
            shared.sel.insert(k);
        }
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Layer").color(INK_3));
        for (i, lname) in crate::ui::theme::LAYER_NAMES.iter().enumerate() {
            if crate::ui::theme::segment_btn(ui, lname, *shared.layer == i).clicked() {
                *shared.layer = i;
            }
        }
    });

    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        for &st in &AdvSubtab::ALL {
            if crate::ui::theme::segment_btn(ui, st.title(), *subtab == st).clicked() {
                *subtab = st;
                *adv_edit = None;
                *adv_slot = None;
            }
        }
    });

    ui.add_space(10.0);

    let active_layer = *shared.layer;
    let key_name_at = |layer: usize, r: u8, c: u8| -> String {
        shared
            .config
            .and_then(|cfg| cfg.layers.get(layer).or_else(|| cfg.layers.first()))
            .and_then(|rows| rows.get(r as usize))
            .and_then(|row| row.get(c as usize))
            .map(|cell| cap_legend(cell.kc))
            .unwrap_or_else(|| format!("r{r}c{c}"))
    };

    panel_frame().show(ui, |ui| {
        if let Some(ed) = adv_edit.as_mut() {
            let mut close_editor = false;
            let title = match ed {
                AdvEdit::Rs { .. } => "Rappy Snappy (RS)",
                AdvEdit::Socd { .. } => "SOCD (Snap Tap)",
                AdvEdit::Mt { .. } => "Mod-Tap (MT)",
                AdvEdit::Dks { .. } => "Dynamic Key Stroke (DKS)",
            };

            ui.horizontal(|ui| {
                crate::ui::theme::section_heading(ui, title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_btn(ui, "Save").clicked() {
                        match ed {
                            AdvEdit::Rs {
                                index,
                                rs_apc_lv,
                                rt_sw,
                                k1,
                                k2,
                            } => {
                                if let (Some((k1r, k1c, _)), Some((k2r, k2c, _))) = (*k1, *k2) {
                                    actions.push(TabAction::SaveAdvancedKey(AdvancedKey {
                                        index: *index,
                                        mode: "RS".into(),
                                        id: 0,
                                        rs_apc_lv: *rs_apc_lv,
                                        gapc_sw: 0,
                                        rt_sw: *rt_sw,
                                        key1_row: k1r,
                                        key1_col: k1c,
                                        key2_row: k2r,
                                        key2_col: k2c,
                                        layer: active_layer as u8,
                                    }));
                                    close_editor = true;
                                } else {
                                    actions.push(TabAction::Toast("Pick both keys first".into(), true));
                                }
                            }
                            AdvEdit::Socd {
                                index,
                                mode,
                                rs_apc_lv,
                                rt_sw,
                                k1,
                                k2,
                            } => {
                                if let (Some((k1r, k1c, _)), Some((k2r, k2c, _))) = (*k1, *k2) {
                                    actions.push(TabAction::SaveAdvancedKey(AdvancedKey {
                                        index: *index,
                                        mode: mode.clone(),
                                        id: 0,
                                        rs_apc_lv: *rs_apc_lv,
                                        gapc_sw: 0,
                                        rt_sw: *rt_sw,
                                        key1_row: k1r,
                                        key1_col: k1c,
                                        key2_row: k2r,
                                        key2_col: k2c,
                                        layer: active_layer as u8,
                                    }));
                                    close_editor = true;
                                } else {
                                    actions.push(TabAction::Toast("Pick both keys first".into(), true));
                                }
                            }
                            AdvEdit::Mt {
                                index,
                                tap,
                                hold,
                                timer_ms,
                            } => {
                                if *tap == 0 && *hold == 0 {
                                    actions.push(TabAction::Toast(
                                        "Set at least one keystroke".into(),
                                        true,
                                    ));
                                } else {
                                    actions.push(TabAction::SaveTapDance(TapDance {
                                        index: *index,
                                        tap: *tap,
                                        hold: *hold,
                                        timer_ms: *timer_ms,
                                    }));
                                    close_editor = true;
                                }
                            }
                            AdvEdit::Dks { index, actions: acts } => {
                                actions.push(TabAction::SaveDks(Dks {
                                    index: *index,
                                    actions: acts
                                        .iter()
                                        .map(|a| DksAction::from_keycode(a.keycode, a.status))
                                        .collect(),
                                }));
                                close_editor = true;
                            }
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        close_editor = true;
                    }
                    if danger_btn(ui, "Delete").clicked() {
                        match ed {
                            AdvEdit::Rs { index, .. } | AdvEdit::Socd { index, .. } => {
                                actions.push(TabAction::DeleteAdvancedKey(*index));
                            }
                            AdvEdit::Mt { index, .. } => {
                                actions.push(TabAction::DeleteTapDance(*index));
                            }
                            AdvEdit::Dks { index, .. } => {
                                actions.push(TabAction::DeleteDks(*index));
                            }
                        }
                        close_editor = true;
                    }
                });
            });

            ui.separator();
            ui.add_space(8.0);

            match ed {
                AdvEdit::Rs {
                    rs_apc_lv,
                    rt_sw,
                    k1,
                    k2,
                    ..
                } => {
                    ui.columns(2, |cols| {
                        let ui = &mut cols[0];
                        ui.label(RichText::new("Type: Rappy Snappy (RS)").strong().color(INK));
                        ui.label(
                            RichText::new(
                                "Rappy Snappy watches two keys and activates whichever is pressed deeper. Press A, then press D further than A, and D takes over immediately; release D and A comes back.",
                            )
                            .color(INK_3)
                            .size(12.5),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Key1").color(INK_2));
                                let lbl = k1.map(|(_, _, kc)| kc_name(kc)).unwrap_or_default();
                                if key_box_btn(ui, &lbl, *adv_slot == Some(AdvSlotPick::Key1))
                                    .clicked()
                                {
                                    *adv_slot = Some(AdvSlotPick::Key1);
                                    actions.push(TabAction::Toast(
                                        "Click a key on the board above".into(),
                                        false,
                                    ));
                                }
                            });
                            ui.add_space(16.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Key2").color(INK_2));
                                let lbl = k2.map(|(_, _, kc)| kc_name(kc)).unwrap_or_default();
                                if key_box_btn(ui, &lbl, *adv_slot == Some(AdvSlotPick::Key2))
                                    .clicked()
                                {
                                    *adv_slot = Some(AdvSlotPick::Key2);
                                    actions.push(TabAction::Toast(
                                        "Click a key on the board above".into(),
                                        false,
                                    ));
                                }
                            });
                        });

                        let ui = &mut cols[1];
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Quick trigger").strong());
                            let mut qt = *rt_sw != 0;
                            if toggle_switch(ui, &mut qt).changed() {
                                *rt_sw = if qt { 1 } else { 0 };
                            }
                        });
                        ui.add_space(12.0);
                        ui.label(RichText::new("Trigger Travel").strong());
                        ui.horizontal(|ui| {
                            let mut v = *rs_apc_lv as i32;
                            crate::ui::theme::accent_slider(ui, egui::Slider::new(&mut v, 1..=340).show_value(false));
                            *rs_apc_lv = v as u16;
                            ui.label(format!("{:.2} mm", *rs_apc_lv as f32 / 100.0));
                        });
                    });
                }
                AdvEdit::Socd {
                    mode,
                    rs_apc_lv,
                    rt_sw,
                    k1,
                    k2,
                    ..
                } => {
                    ui.columns(3, |cols| {
                        let ui = &mut cols[0];
                        ui.label(RichText::new("Type: Snap Tap (SOCD)").strong().color(INK));
                        ui.label(
                            RichText::new(
                                "SOCD (Simultaneous Opposing Cardinal Directions) decides what to do when two opposing direction keys are held at once.",
                            )
                            .color(INK_3)
                            .size(12.5),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Key1").color(INK_2));
                                let lbl = k1.map(|(_, _, kc)| kc_name(kc)).unwrap_or_default();
                                if key_box_btn(ui, &lbl, *adv_slot == Some(AdvSlotPick::Key1))
                                    .clicked()
                                {
                                    *adv_slot = Some(AdvSlotPick::Key1);
                                    actions.push(TabAction::Toast(
                                        "Click a key on the board above".into(),
                                        false,
                                    ));
                                }
                            });
                            ui.add_space(16.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Key2").color(INK_2));
                                let lbl = k2.map(|(_, _, kc)| kc_name(kc)).unwrap_or_default();
                                if key_box_btn(ui, &lbl, *adv_slot == Some(AdvSlotPick::Key2))
                                    .clicked()
                                {
                                    *adv_slot = Some(AdvSlotPick::Key2);
                                    actions.push(TabAction::Toast(
                                        "Click a key on the board above".into(),
                                        false,
                                    ));
                                }
                            });
                        });

                        let ui = &mut cols[1];
                        ui.label(RichText::new("Behavioral patterns").strong().color(INK));
                        ui.add_space(6.0);
                        for (m, lbl, help) in [
                            ("SOCD", "Last Input Priority", "The most recently pressed key wins. The classic counter-strafing setup."),
                            ("SOCD_KEY1", "Absolute Key1 Priority", "Key 1 always wins while both are held."),
                            ("SOCD_KEY2", "Absolute Key2 Priority", "Key 2 always wins while both are held."),
                            ("SOCD_BALANCE", "Neutral", "Holding both cancels out to nothing, like a physical switch."),
                        ] {
                            let selected = mode == m;
                            if ui
                                .radio(selected, lbl)
                                .on_hover_text(help)
                                .clicked()
                            {
                                *mode = m.to_string();
                            }
                        }

                        let ui = &mut cols[2];
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Quick trigger").strong());
                            let mut qt = *rt_sw != 0;
                            if toggle_switch(ui, &mut qt).changed() {
                                *rt_sw = if qt { 1 } else { 0 };
                            }
                        });
                        ui.add_space(12.0);
                        ui.label(RichText::new("Trigger Travel").strong());
                        ui.horizontal(|ui| {
                            let mut v = *rs_apc_lv as i32;
                            crate::ui::theme::accent_slider(ui, egui::Slider::new(&mut v, 1..=340).show_value(false));
                            *rs_apc_lv = v as u16;
                            ui.label(format!("{:.2} mm", *rs_apc_lv as f32 / 100.0));
                        });
                    });
                }
                AdvEdit::Mt {
                    tap,
                    hold,
                    timer_ms,
                    ..
                } => {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(
                                "A single click and a long press each send a different keystroke. The long press can also switch layer.",
                            )
                            .color(INK_3)
                            .size(12.5),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Single Click");
                                let lbl = if *tap != 0 { kc_name(*tap) } else { String::new() };
                                if key_box_btn(ui, &lbl, *adv_slot == Some(AdvSlotPick::Tap))
                                    .clicked()
                                {
                                    *adv_slot = Some(AdvSlotPick::Tap);
                                    actions.push(TabAction::Toast(
                                        "Click a key in the picker below".into(),
                                        false,
                                    ));
                                }
                            });
                            ui.add_space(32.0);
                            ui.vertical(|ui| {
                                ui.label("Long Press");
                                let lbl = if *hold != 0 { kc_name(*hold) } else { String::new() };
                                if key_box_btn(ui, &lbl, *adv_slot == Some(AdvSlotPick::Hold))
                                    .clicked()
                                {
                                    *adv_slot = Some(AdvSlotPick::Hold);
                                    actions.push(TabAction::Toast(
                                        "Click a key in the picker below".into(),
                                        false,
                                    ));
                                }
                            });
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Press and hold time").strong());
                            let mut t = *timer_ms as i32;
                            crate::ui::theme::accent_slider(ui, egui::Slider::new(&mut t, 10..=1000).step_by(10.0).show_value(false));
                            *timer_ms = t as u16;
                            ui.label(format!("{} ms", *timer_ms));
                        });
                    });
                    ui.add_space(10.0);
                    if let Some(kc) = draw_100_picker(ui) {
                        match adv_slot {
                            Some(AdvSlotPick::Tap) => {
                                *tap = kc;
                                *adv_slot = None;
                            }
                            Some(AdvSlotPick::Hold) => {
                                *hold = kc;
                                *adv_slot = None;
                            }
                            _ => actions.push(TabAction::Toast("Pick a slot above first".into(), true)),
                        }
                    }
                }
                AdvEdit::Dks { actions: acts, .. } => {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(
                                "Binds one key to up to four keystrokes depending on how far it is pressed and released.",
                            )
                            .color(INK_3)
                            .size(12.5),
                        );
                        ui.add_space(10.0);
                        egui::Grid::new("dks_grid")
                            .num_columns(5)
                            .spacing([14.0, 10.0])
                            .show(ui, |ui| {
                                ui.label("");
                                for z in ["Down 1.00mm", "Down 3.00mm", "Up 3.00mm", "Up 1.00mm"] {
                                    ui.label(RichText::new(z).color(INK_2).size(11.5));
                                }
                                ui.end_row();

                                for (row, act) in acts.iter_mut().enumerate().take(4) {
                                    let lbl = if act.keycode != 0 {
                                        kc_name(act.keycode)
                                    } else {
                                        String::new()
                                    };
                                    if key_box_btn(
                                        ui,
                                        &lbl,
                                        *adv_slot == Some(AdvSlotPick::Dks(row)),
                                    )
                                    .clicked()
                                    {
                                        *adv_slot = Some(AdvSlotPick::Dks(row));
                                        actions.push(TabAction::Toast(
                                            "now click a key in the picker below".into(),
                                            false,
                                        ));
                                    }
                                    for (col, stage_tip) in [
                                        (0, "Trigger on press at 1.00 mm"),
                                        (1, "Trigger on press at 3.00 mm"),
                                        (2, "Trigger on release at 3.00 mm"),
                                        (3, "Trigger on release at 1.00 mm"),
                                    ] {
                                        let on = ((act.status >> col) & 1) != 0;
                                        let btn = egui::Button::new(
                                            RichText::new(if on { "●" } else { "+" })
                                                .size(16.0)
                                                .color(if on { ACCENT } else { INK_3 }),
                                        )
                                        .min_size(Vec2::new(64.0, 38.0));
                                        if ui.add(btn).on_hover_text(stage_tip).clicked() {
                                            act.toggle_stage(col);
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                    ui.add_space(10.0);
                    if let Some(kc) = draw_100_picker(ui) {
                        if let Some(AdvSlotPick::Dks(row)) = *adv_slot {
                            acts[row].keycode = kc;
                            *adv_slot = None;
                        } else {
                            actions.push(TabAction::Toast("Pick a slot above first".into(), true));
                        }
                    }
                }
            }

            if close_editor {
                *adv_edit = None;
                *adv_slot = None;
            }
            return;
        }

        // List view
        match *subtab {
            AdvSubtab::Rs | AdvSubtab::Socd => {
                let want_rs = *subtab == AdvSubtab::Rs;
                let filtered: Vec<&AdvancedKey> = aks
                    .iter()
                    .copied()
                    .filter(|a| {
                        let m = a.mode_enum();
                        if want_rs {
                            m == AdvancedKeyMode::Rs
                        } else {
                            matches!(
                                m,
                                AdvancedKeyMode::Socd
                                    | AdvancedKeyMode::SocdKey1
                                    | AdvancedKeyMode::SocdKey2
                                    | AdvancedKeyMode::SocdBalance
                            )
                        }
                    })
                    .collect();

                if filtered.is_empty() {
                    ui.label(RichText::new("Nothing bound yet in this profile.").color(INK_3));
                } else {
                    let mut edit_layer_target: Option<usize> = None;
                    for a in filtered {
                        let bind_layer = a.layer as usize;
                        let layer_lbl = crate::ui::theme::LAYER_NAMES
                            .get(bind_layer)
                            .copied()
                            .unwrap_or("Layer");
                        subpanel_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("#{}", a.index)).color(INK_3));
                                ui.label(
                                    RichText::new(key_name_at(bind_layer, a.key1_row, a.key1_col))
                                        .strong(),
                                );
                                ui.label("+");
                                ui.label(
                                    RichText::new(key_name_at(bind_layer, a.key2_row, a.key2_col))
                                        .strong(),
                                );
                                ui.label(RichText::new(a.mode_enum().label()).color(INK_2));
                                ui.label(RichText::new(format!("· {layer_lbl}")).color(INK_3).size(11.5));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if danger_btn(ui, "Delete").clicked() {
                                        actions.push(TabAction::DeleteAdvancedKey(a.index));
                                    }
                                    if ui.button("Edit").clicked() {
                                        edit_layer_target = Some(
                                            bind_layer.min(crate::ui::theme::LAYER_NAMES.len() - 1),
                                        );
                                        let kc1 = shared
                                            .config
                                            .and_then(|c| c.layers.get(bind_layer).or_else(|| c.layers.first()))
                                            .and_then(|rows| rows.get(a.key1_row as usize))
                                            .and_then(|row| row.get(a.key1_col as usize))
                                            .map(|cell| cell.kc)
                                            .unwrap_or(0);
                                        let kc2 = shared
                                            .config
                                            .and_then(|c| c.layers.get(bind_layer).or_else(|| c.layers.first()))
                                            .and_then(|rows| rows.get(a.key2_row as usize))
                                            .and_then(|row| row.get(a.key2_col as usize))
                                            .map(|cell| cell.kc)
                                            .unwrap_or(0);
                                        *adv_edit = if want_rs {
                                            Some(AdvEdit::Rs {
                                                index: a.index,
                                                rs_apc_lv: a.rs_apc_lv,
                                                rt_sw: a.rt_sw,
                                                k1: Some((a.key1_row, a.key1_col, kc1)),
                                                k2: Some((a.key2_row, a.key2_col, kc2)),
                                            })
                                        } else {
                                            Some(AdvEdit::Socd {
                                                index: a.index,
                                                mode: a.mode.clone(),
                                                rs_apc_lv: a.rs_apc_lv,
                                                rt_sw: a.rt_sw,
                                                k1: Some((a.key1_row, a.key1_col, kc1)),
                                                k2: Some((a.key2_row, a.key2_col, kc2)),
                                            })
                                        };
                                    }
                                    ui.label(
                                        RichText::new(format!(
                                            "{:.2}mm{}",
                                            a.rs_apc_lv as f32 / 100.0,
                                            if a.rt_sw != 0 { " · quick" } else { "" }
                                        ))
                                        .color(INK_3),
                                    );
                                });
                            });
                        });
                    }
                    if let Some(target_layer) = edit_layer_target {
                        *shared.layer = target_layer;
                    }
                }

                ui.add_space(10.0);
                if ui
                    .add_sized([ui.available_width(), 34.0], egui::Button::new("+ Add binding"))
                    .clicked()
                {
                    if total_bound >= 20 {
                        actions.push(TabAction::Toast("advanced key limit (20) reached".into(), true));
                    } else {
                    let used: BTreeSet<u8> = aks.iter().map(|a| a.index).collect();
                    if let Some(free) = (0u8..16).find(|i| !used.contains(i)) {
                        *adv_edit = if want_rs {
                            Some(AdvEdit::Rs {
                                index: free,
                                rs_apc_lv: 30,
                                rt_sw: 1,
                                k1: None,
                                k2: None,
                            })
                        } else {
                            Some(AdvEdit::Socd {
                                index: free,
                                mode: "SOCD".into(),
                                rs_apc_lv: 30,
                                rt_sw: 1,
                                k1: None,
                                k2: None,
                            })
                        };
                        *adv_slot = None;
                    } else {
                        actions.push(TabAction::Toast("no free slot".into(), true));
                    }
                    }
                }
            }
            AdvSubtab::Mt => {
                if tds.is_empty() {
                    ui.label(RichText::new("Nothing bound yet in this profile.").color(INK_3));
                } else {
                    for t in &tds {
                        subpanel_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("#{}", t.index)).color(INK_3));
                                ui.label(format!("tap {}", kc_name(t.tap)));
                                ui.label(format!("hold {}", kc_name(t.hold)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if danger_btn(ui, "Delete").clicked() {
                                        actions.push(TabAction::DeleteTapDance(t.index));
                                    }
                                    if ui.button("Edit").clicked() {
                                        *adv_edit = Some(AdvEdit::Mt {
                                            index: t.index,
                                            tap: t.tap,
                                            hold: t.hold,
                                            timer_ms: t.timer_ms,
                                        });
                                    }
                                    ui.label(RichText::new(format!("{}ms", t.timer_ms)).color(INK_3));
                                });
                            });
                        });
                    }
                }
                ui.add_space(10.0);
                if ui
                    .add_sized([ui.available_width(), 34.0], egui::Button::new("+ Add binding"))
                    .clicked()
                {
                    if total_bound >= 20 {
                        actions.push(TabAction::Toast("advanced key limit (20) reached".into(), true));
                    } else {
                    let used: BTreeSet<u8> = tds.iter().map(|t| t.index).collect();
                    if let Some(free) = (0u8..16).find(|i| !used.contains(i)) {
                        *adv_edit = Some(AdvEdit::Mt {
                            index: free,
                            tap: 0,
                            hold: 0,
                            timer_ms: 200,
                        });
                        *adv_slot = None;
                    } else {
                        actions.push(TabAction::Toast("no free slot".into(), true));
                    }
                    }
                }
            }
            AdvSubtab::Dks => {
                if dkss.is_empty() {
                    ui.label(RichText::new("Nothing bound yet in this profile.").color(INK_3));
                } else {
                    for d in &dkss {
                        subpanel_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("#{}", d.index)).color(INK_3));
                                for a in &d.actions {
                                    let txt = if a.keycode != 0 {
                                        kc_name(a.keycode)
                                    } else {
                                        "-".into()
                                    };
                                    ui.label(txt);
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if danger_btn(ui, "Delete").clicked() {
                                        actions.push(TabAction::DeleteDks(d.index));
                                    }
                                    if ui.button("Edit").clicked() {
                                        let arr = [
                                            d.actions.first().cloned().unwrap_or_else(|| DksAction::from_keycode(0, 0)),
                                            d.actions.get(1).cloned().unwrap_or_else(|| DksAction::from_keycode(0, 0)),
                                            d.actions.get(2).cloned().unwrap_or_else(|| DksAction::from_keycode(0, 0)),
                                            d.actions.get(3).cloned().unwrap_or_else(|| DksAction::from_keycode(0, 0)),
                                        ];
                                        *adv_edit = Some(AdvEdit::Dks {
                                            index: d.index,
                                            actions: arr,
                                        });
                                    }
                                });
                            });
                        });
                    }
                }
                ui.add_space(10.0);
                if ui
                    .add_sized([ui.available_width(), 34.0], egui::Button::new("+ Add binding"))
                    .clicked()
                {
                    if total_bound >= 20 {
                        actions.push(TabAction::Toast("advanced key limit (20) reached".into(), true));
                    } else {
                    let used: BTreeSet<u8> = dkss.iter().map(|d| d.index).collect();
                    if let Some(free) = (0u8..16).find(|i| !used.contains(i)) {
                        *adv_edit = Some(AdvEdit::Dks {
                            index: free,
                            actions: [
                                DksAction::from_keycode(0, 0),
                                DksAction::from_keycode(0, 0),
                                DksAction::from_keycode(0, 0),
                                DksAction::from_keycode(0, 0),
                            ],
                        });
                        *adv_slot = None;
                    } else {
                        actions.push(TabAction::Toast("no free slot".into(), true));
                    }
                    }
                }
            }
        }
    });
}
