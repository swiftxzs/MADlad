use egui::{Color32, CornerRadius, RichText, Stroke};

use crate::sampler::KeymapOverview;
use crate::ui::keyboard::{draw_board, BoardMode};
use crate::ui::picker::{draw_categorized_picker, PickCategory};
use crate::ui::state::SharedViewRefs;
use crate::ui::tabs::TabAction;
use crate::ui::theme::{primary_btn, ACCENT, GOOD, INK, INK_2, INK_3, WARN};

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    km_overview: Option<&KeymapOverview>,
    pick_cat: &mut PickCategory,
    actions: &mut Vec<TabAction>,
) {
    let cols = shared.config.map(|c| c.cols).unwrap_or(15);
    let editing = shared.editing_name.unwrap_or("");

    // Keymap status banner
    if let Some(ov) = km_overview {
        let others: Vec<&str> = ov
            .same
            .iter()
            .filter(|n| n.as_str() != editing)
            .map(|s| s.as_str())
            .collect();
        let shared_txt = if others.is_empty() {
            "No other profile currently matches it.".to_string()
        } else {
            format!(
                "Also matches {}, so switching between them leaves your key bindings alone.",
                others.join(", ")
            )
        };

        let (bg, brd, icon, msg) = if !ov.has_keymap {
            (
                Color32::from_rgba_unmultiplied(34, 197, 94, 22),
                Color32::from_rgba_unmultiplied(34, 197, 94, 76),
                "[i]",
                format!(
                    "Editing the keyboard's key bindings directly. {} has no saved keymap of its own, so it will never change them when it becomes active. {}",
                    editing, shared_txt
                ),
            )
        } else if ov.matches {
            (
                Color32::from_rgba_unmultiplied(34, 197, 94, 22),
                Color32::from_rgba_unmultiplied(34, 197, 94, 76),
                "[OK]",
                format!(
                    "The keyboard is running {}'s key bindings. {}",
                    editing, shared_txt
                ),
            )
        } else {
            let reason = if ov.incompatible {
                ov.reason.clone()
            } else {
                format!(
                    "{} has different key bindings from the ones currently on the keyboard ({} key{} differ). Key bindings are stored on the keyboard itself and are never changed by an automatic profile switch, because unlike every other setting they cannot be applied without writing to its permanent memory.",
                    editing,
                    ov.keys_differ,
                    if ov.keys_differ == 1 { "" } else { "s" }
                )
            };
            (
                Color32::from_rgba_unmultiplied(251, 146, 60, 25),
                Color32::from_rgba_unmultiplied(251, 146, 60, 90),
                "[!]",
                reason,
            )
        };

        egui::Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0, brd))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(icon)
                            .strong()
                            .color(if ov.has_keymap && !ov.matches { WARN } else { GOOD }),
                    );
                    ui.label(RichText::new(msg).color(INK_2).size(12.5));
                });
                if !ov.has_keymap {
                    ui.add_space(6.0);
                    if ui.button("Save current keys to this profile").clicked() {
                        actions.push(TabAction::CaptureProfileKeymap(editing.to_string()));
                    }
                } else if !ov.matches {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if !ov.incompatible && primary_btn(ui, "Apply this profile's keys").clicked()
                        {
                            actions.push(TabAction::ApplyProfileKeymap(editing.to_string()));
                        }
                        if ui.button("Use the keyboard's current keys instead").clicked() {
                            actions.push(TabAction::CaptureProfileKeymap(editing.to_string()));
                        }
                    });
                }
            });
        ui.add_space(12.0);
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

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Edit Layer").color(INK_3));
        for (i, lname) in ["Normal Layer", "FN1", "FN2(Mac)", "FN3"].iter().enumerate() {
            let on = *shared.layer == i;
            let btn = egui::Button::new(
                RichText::new(*lname).color(if on { crate::ui::theme::ON_ACCENT } else { INK_2 }),
            )
            .fill(if on { ACCENT } else { Color32::from_rgba_unmultiplied(255, 255, 255, 14) });
            if ui.add(btn).clicked() {
                *shared.layer = i;
            }
        }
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
                "select a key on the board first".into(),
                true,
            ));
        }
    }

    ui.add_space(8.0);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new("Select a key on the board above, then click its new binding here.")
                .color(INK_3)
                .size(12.5),
        );
    });
    let _ = INK;
}
