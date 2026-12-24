use egui::{Color32, CornerRadius, RichText, Stroke};

use crate::keycodes::is_legacy_rgb;
use crate::sampler::KeymapOverview;
use crate::ui::keyboard::{draw_board, BoardMode};
use crate::ui::picker::{draw_categorized_picker, PickCategory};
use crate::ui::state::SharedViewRefs;
use crate::ui::tabs::TabAction;
use crate::ui::theme::{
    primary_btn, primary_btn_enabled, segment_btn, BORDER, GOOD, INK_2, INK_3, LAYER_NAMES,
    PANEL_BG, WARN,
};

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    km_overview: Option<&KeymapOverview>,
    pick_cat: &mut PickCategory,
    actions: &mut Vec<TabAction>,
) {
    let cols = shared.config.map(|c| c.cols).unwrap_or(15);
    let board_name = shared.config.map(|c| c.board.as_str()).unwrap_or("");
    let product_string = shared.config.and_then(|c| c.product_string.as_deref());
    let writes_allowed = shared.config.map(|c| c.writes_allowed).unwrap_or(false);
    let editing = shared.editing_name.unwrap_or("");

    // One-click repair banner when any layer or saved profile holds legacy dead RGB keycodes (0x7800..=0x780A)
    let legacy_rgb_count: usize = shared
        .config
        .map(|cfg| {
            cfg.layers
                .iter()
                .flat_map(|rows| rows.iter())
                .flat_map(|row| row.iter())
                .filter(|cell| is_legacy_rgb(cell.kc))
                .count()
        })
        .unwrap_or(0);
    let profile_legacy_rgb_count: usize = shared
        .edit_doc
        .and_then(|p| p.keymap_hex.as_deref())
        .and_then(|h| hex::decode(h).ok())
        .map(|bytes| {
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .filter(|c| is_legacy_rgb(u16::from_be_bytes([c[0], c[1]])))
                .count()
        })
        .unwrap_or(0);
    if legacy_rgb_count > 0 || profile_legacy_rgb_count > 0 {
        let banner_msg = if legacy_rgb_count > 0 {
            format!(
                "Found {legacy_rgb_count} legacy RGB key{} (0x7800-0x780A) that this keyboard ignores. Repair updates the board and saved profiles.",
                if legacy_rgb_count == 1 { "" } else { "s" }
            )
        } else {
            format!(
                "Found {profile_legacy_rgb_count} legacy RGB key{} (0x7800-0x780A) in {editing}'s saved keymap. Repair updates saved profiles.",
                if profile_legacy_rgb_count == 1 { "" } else { "s" }
            )
        };
        let locked_tip =
            "Writing is locked on this board. Enable writing in the Device tab to repair RGB keys.";
        egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(251, 146, 60, 24))
            .stroke(Stroke::new(1.0_f32, WARN))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (dot, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, WARN);
                    ui.label(RichText::new(banner_msg).color(INK_2).size(12.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let resp = primary_btn_enabled(ui, writes_allowed, "Repair RGB keys")
                            .on_disabled_hover_text(locked_tip);
                        if resp.clicked() {
                            actions.push(TabAction::RepairLegacyRgb);
                        }
                    });
                });
            });
        ui.add_space(8.0);
    }

    // Compact keymap sync status bar
    if let Some(ov) = km_overview {
        let is_mismatch = ov.has_keymap && !ov.matches;
        let dot_col = if is_mismatch { WARN } else { GOOD };
        let msg = if !ov.has_keymap {
            format!("Editing onboard keymap directly ({editing} has no saved keymap).")
        } else if ov.matches {
            format!("Board matches {editing}'s keymap.")
        } else if ov.incompatible {
            ov.reason.clone()
        } else {
            format!(
                "{editing} differs from onboard keymap on {} key{} (not auto-switched).",
                ov.keys_differ,
                if ov.keys_differ == 1 { "" } else { "s" }
            )
        };

        egui::Frame::new()
            .fill(PANEL_BG)
            .stroke(Stroke::new(
                1.0_f32,
                if is_mismatch { WARN } else { BORDER },
            ))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (dot, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, dot_col);
                    ui.label(RichText::new(msg).color(INK_2).size(12.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !ov.has_keymap {
                            if ui.button("Save to profile").clicked() {
                                actions.push(TabAction::CaptureProfileKeymap(editing.to_string()));
                            }
                        } else if !ov.matches {
                            if ui.button("Capture from board").clicked() {
                                actions.push(TabAction::CaptureProfileKeymap(editing.to_string()));
                            }
                            if !ov.incompatible && primary_btn(ui, "Apply to board").clicked() {
                                actions.push(TabAction::ApplyProfileKeymap(editing.to_string()));
                            }
                        }
                    });
                });
            });
        ui.add_space(10.0);
    }

    // Physical board
    let avail = ui.available_width();
    let unit_px = ((avail - 32.0) / 16.6).clamp(32.0, 54.0);
    ui.vertical_centered(|ui| {
        let res = draw_board(
            ui,
            BoardMode::Keys,
            shared.config,
            shared.edit_doc,
            Some(shared.snapshot),
            shared.sel,
            *shared.layer,
            false,
            unit_px,
        );
        if let Some(k) = res.clicked_key {
            shared.sel.clear();
            shared.sel.insert(k);
        }
    });

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Layer").color(INK_3));
        for (i, lname) in LAYER_NAMES.iter().enumerate() {
            if segment_btn(ui, lname, *shared.layer == i).clicked() {
                *shared.layer = i;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Select a key above, then pick its binding below.")
                    .color(INK_3)
                    .size(12.0),
            );
        });
    });

    ui.add_space(10.0);
    let macros = shared.config.map(|c| c.macros.as_slice()).unwrap_or(&[]);
    if let Some(kc) = draw_categorized_picker(
        ui,
        pick_cat,
        macros,
        shared.show_lighting,
        board_name,
        product_string,
    ) {
        if let Some(&key_idx) = shared.sel.iter().next() {
            let row = key_idx / cols;
            let col = key_idx % cols;
            actions.push(TabAction::SetKeycode {
                layer: *shared.layer,
                row,
                col,
                keycode: kc,
            });
        } else {
            actions.push(TabAction::Toast(
                "Select a key on the board first".into(),
                true,
            ));
        }
    }
}
