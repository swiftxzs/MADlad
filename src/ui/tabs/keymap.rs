use egui::{CornerRadius, RichText, Stroke};

use crate::sampler::KeymapOverview;
use crate::ui::keyboard::{draw_board, BoardMode};
use crate::ui::picker::{draw_categorized_picker, PickCategory};
use crate::ui::state::SharedViewRefs;
use crate::ui::tabs::TabAction;
use crate::ui::theme::{
    primary_btn, segment_btn, BORDER, GOOD, INK_2, INK_3, LAYER_NAMES, PANEL_BG, WARN,
};

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    km_overview: Option<&KeymapOverview>,
    pick_cat: &mut PickCategory,
    actions: &mut Vec<TabAction>,
) {
    let cols = shared.config.map(|c| c.cols).unwrap_or(15);
    let editing = shared.editing_name.unwrap_or("");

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
    if let Some(kc) = draw_categorized_picker(ui, pick_cat, macros, shared.show_lighting) {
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
