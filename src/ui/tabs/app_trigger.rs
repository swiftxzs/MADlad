use egui::{CornerRadius, RichText, Stroke};

use crate::profile::TriggerRule;
use crate::ui::state::{AppTriggerDraft, SharedViewRefs};
use crate::ui::tabs::TabAction;
use crate::ui::theme::{
    panel_frame, primary_btn, section_heading, BORDER, DANGER, INK, INK_2, INK_3,
};

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    draft: &mut AppTriggerDraft,
    actions: &mut Vec<TabAction>,
) {
    let editing = shared.editing_name.unwrap_or("");
    let is_default = shared.default_profile == editing && !editing.is_empty();
    let other = if !shared.default_profile.is_empty() && !is_default {
        shared.default_profile
    } else {
        ""
    };

    panel_frame().show(ui, |ui| {
        ui.set_max_width(840.0);
        section_heading(ui, "Automatic profile switching");
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Choose the programs that switch the keyboard to {editing}. Leave blank for a profile you only select manually."
            ))
            .color(INK_3)
            .size(12.5),
        );

        ui.add_space(14.0);
        let def_bg = if is_default {
            crate::ui::theme::ACCENT_DIM
        } else {
            crate::ui::theme::NESTED_BG
        };
        let def_brd = if is_default {
            crate::ui::theme::ACCENT
        } else {
            BORDER
        };
        egui::Frame::new()
            .fill(def_bg)
            .stroke(Stroke::new(1.0_f32, def_brd))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                let mut chk = is_default;
                if ui
                    .checkbox(
                        &mut chk,
                        RichText::new("Make this the default profile")
                            .strong()
                            .color(INK),
                    )
                    .changed()
                {
                    actions.push(TabAction::SetDefaultProfile {
                        name: editing.to_string(),
                        make_default: chk,
                    });
                }
                let mut sub = "Used when no other profile's app is in the foreground.".to_string();
                if !other.is_empty() {
                    sub.push_str(&format!(" {other} holds it now."));
                }
                ui.label(RichText::new(sub).color(INK_3).size(12.0));
            });

        ui.add_space(14.0);
        ui.add_enabled_ui(!is_default, |ui| {
            ui.horizontal_wrapped(|ui| {
                let selected_label = if draft.running_procs.is_empty() {
                    "— Running programs —".to_string()
                } else {
                    let p = &draft.running_procs[draft
                        .selected_proc_idx
                        .min(draft.running_procs.len().saturating_sub(1))];
                    let title: String = p.title.chars().take(40).collect();
                    format!("{}  —  {}", p.exe, title)
                };

                egui::ComboBox::from_id_salt("ap_proc_combo")
                    .width(320.0)
                    .selected_text(selected_label)
                    .show_ui(ui, |ui| {
                        for (idx, p) in draft.running_procs.iter().enumerate() {
                            let title: String = p.title.chars().take(40).collect();
                            let lbl = format!("{}  —  {}", p.exe, title);
                            if ui
                                .selectable_label(draft.selected_proc_idx == idx, lbl)
                                .clicked()
                            {
                                draft.selected_proc_idx = idx;
                                let target =
                                    draft.focused_row.min(draft.rows.len().saturating_sub(1));
                                if let Some(row) = draft.rows.get_mut(target) {
                                    row.exe = p.exe.clone();
                                }
                            }
                        }
                    });

                if ui.button("Refresh").clicked() {
                    actions.push(TabAction::RefreshProcesses);
                }
                if ui.button("Browse for .exe...").clicked() {
                    actions.push(TabAction::BrowseExe);
                }
            });

            ui.add_space(12.0);
            let mut remove_idx: Option<usize> = None;
            for (i, row) in draft.rows.iter_mut().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Executable").color(INK_2));
                    let r1 = ui.add(
                        egui::TextEdit::singleline(&mut row.exe)
                            .hint_text("e.g. cs2.exe")
                            .desired_width(190.0),
                    );
                    if r1.gained_focus() {
                        draft.focused_row = i;
                    }
                    ui.label(RichText::new("Window title contains").color(INK_2));
                    let r2 = ui.add(
                        egui::TextEdit::singleline(&mut row.title)
                            .hint_text("Optional")
                            .desired_width(180.0),
                    );
                    if r2.gained_focus() {
                        draft.focused_row = i;
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Remove").size(12.0).color(DANGER))
                                .frame(false),
                        )
                        .on_hover_text("Remove this app rule")
                        .clicked()
                    {
                        remove_idx = Some(i);
                    }
                });
            }
            if let Some(i) = remove_idx {
                draft.rows.remove(i);
                if draft.rows.is_empty() {
                    draft.rows.push(TriggerRule::default());
                }
                let clean: Vec<TriggerRule> = draft
                    .rows
                    .iter()
                    .filter(|r| !r.exe.trim().is_empty() || !r.title.trim().is_empty())
                    .cloned()
                    .collect();
                actions.push(TabAction::SaveTriggers(clean));
                actions.push(TabAction::Toast("App trigger removed".into(), false));
            }

            ui.add_space(8.0);
            if ui.button("+ Add another app").clicked() {
                draft.rows.push(TriggerRule::default());
                draft.focused_row = draft.rows.len() - 1;
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if primary_btn(ui, "Save triggers").clicked() {
                    let clean: Vec<TriggerRule> = draft
                        .rows
                        .iter()
                        .map(|r| TriggerRule {
                            exe: r.exe.trim().to_string(),
                            title: r.title.trim().to_string(),
                        })
                        .filter(|r| !r.exe.is_empty() || !r.title.is_empty())
                        .collect();
                    let count = clean.len();
                    actions.push(TabAction::SaveTriggers(clean));
                    let msg = if count == 0 {
                        "Triggers cleared".to_string()
                    } else if count == 1 {
                        "1 app trigger saved".to_string()
                    } else {
                        format!("{count} app triggers saved")
                    };
                    actions.push(TabAction::Toast(msg, false));
                }
                if ui.button("Clear all").clicked() {
                    draft.rows = vec![TriggerRule::default()];
                    actions.push(TabAction::SaveTriggers(Vec::new()));
                    actions.push(TabAction::Toast("Triggers cleared".into(), false));
                }
            });
        });

        ui.add_space(12.0);
        let footer = if is_default {
            format!("{editing} is the fallback profile, so it is not bound to any app.")
        } else {
            "Any one of these apps activates the profile. When both fields are filled, both must match.".to_string()
        };
        ui.label(RichText::new(footer).color(INK_3).size(12.0));
    });
}
