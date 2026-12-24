use egui::RichText;

use crate::ui::state::SharedViewRefs;
use crate::ui::tabs::TabAction;
use crate::ui::theme::{danger_btn, panel_frame, primary_btn_enabled, INK, INK_3, WARN};

pub const FIRMWARE_URL: &str = "https://hub.fgg.com.cn/";

pub fn draw(
    ui: &mut egui::Ui,
    shared: &mut SharedViewRefs<'_>,
    diag_write_probe: &mut bool,
    diag_busy: bool,
    actions: &mut Vec<TabAction>,
) {
    let editing = shared.editing_name;
    let cfg = shared.config;
    let connected = shared.snapshot.connected || cfg.is_some();
    let board_name = cfg.map(|c| c.board.as_str()).unwrap_or("Keyboard");
    let proto_ver = cfg.map(|c| c.protocol_version).unwrap_or(0);
    let rows = cfg.map(|c| c.rows).unwrap_or(5);
    let cols = cfg.map(|c| c.cols).unwrap_or(15);
    let total = cfg.map(|c| c.total_keys).unwrap_or(75);
    let verified = cfg.map(|c| c.board_verified).unwrap_or(false);
    let unlocked = cfg.map(|c| c.board_unlocked).unwrap_or(false);

    ui.vertical_centered(|ui| {
        ui.set_max_width(780.0);
        panel_frame().show(ui, |ui| {
            let row_text_w = (ui.available_width() - 220.0).max(200.0);
            let two_btn_text_w = (ui.available_width() - 270.0).max(180.0);

            if !connected {
                ui.label(
                    RichText::new(
                        "Keyboard is currently offline. Reconnect it to run diagnostics, backups, or factory reset.",
                    )
                    .color(WARN)
                    .size(12.5),
                );
                ui.add_space(6.0);
                ui.separator();
            }

            // Row 1: Firmware info
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(row_text_w);
                    ui.label(
                        RichText::new(format!("{board_name} · protocol version {proto_ver}"))
                            .strong()
                            .color(INK),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{rows} x {cols} matrix, {total} keys. Firmware flashing is not implemented here; use the official configurator."
                        ))
                        .color(INK_3)
                        .size(12.5),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button("Update firmware ->")
                        .on_hover_text("Opens the official configurator in your browser")
                        .clicked()
                    {
                        let _ = open::that(FIRMWARE_URL);
                    }
                });
            });

            ui.separator();

            // Row 2: Diagnostic board report
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(row_text_w);
                    ui.label(RichText::new("Send a board report").strong().color(INK));
                    ui.label(
                        RichText::new(if verified {
                            "This board is already confirmed working. A report is still useful if something looks wrong."
                        } else {
                            "This board has not been confirmed on hardware yet. One report is what gets it supported properly."
                        })
                        .color(INK_3)
                        .size(12.5),
                    );
                    ui.add_enabled(connected, egui::Checkbox::new(diag_write_probe, "Include a write test"));
                    ui.label(
                        RichText::new(
                            "Writes one actuation value, reads it back, and restores it. Volatile, so it costs no flash and will not survive a replug even if it fails.",
                        )
                        .color(INK_3)
                        .size(11.5),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if diag_busy {
                        if *diag_write_probe {
                            "Testing board..."
                        } else {
                            "Reading board..."
                        }
                    } else {
                        "Generate report..."
                    };
                    let can_run = connected && !diag_busy;
                    let clicked = if verified {
                        ui.add_enabled(can_run, egui::Button::new(lbl)).clicked()
                    } else {
                        primary_btn_enabled(ui, can_run, lbl).clicked()
                    };
                    if clicked {
                        actions.push(TabAction::GenerateDiagReport {
                            write_probe: *diag_write_probe,
                        });
                    }
                });
            });

            // Row 3: Unlock unverified board
            if cfg.is_some() && !verified {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(row_text_w);
                        ui.label(
                            RichText::new(if unlocked {
                                "Writing is unlocked on this board"
                            } else {
                                "Enable writing on this board"
                            })
                            .strong()
                            .color(INK),
                        );
                        ui.label(
                            RichText::new(if unlocked {
                                "You enabled writing despite this model being unconfirmed. Turn it back off if anything behaves oddly."
                            } else {
                                "Settings are read-only because nobody has confirmed this driver against this model. Reading is always safe; writing uses packet offsets taken from a different board."
                            })
                            .color(INK_3)
                            .size(12.5),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if unlocked {
                            if danger_btn(ui, "Make read-only again").clicked() {
                                actions.push(TabAction::ToggleBoardUnlock(false));
                            }
                        } else if ui.button("Enable writing...").clicked() {
                            actions.push(TabAction::ToggleBoardUnlock(true));
                        }
                    });
                });
            }

            ui.separator();

            // Row 4: Full onboard backup & restore
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(two_btn_text_w);
                    ui.label(RichText::new("Onboard backup & restore").strong().color(INK));
                    ui.label(
                        RichText::new(
                            "Capture a full read-only snapshot of onboard memory to backups/ or restore from a saved backup JSON.",
                        )
                        .color(INK_3)
                        .size(12.5),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(connected, egui::Button::new("Restore backup..."))
                        .clicked()
                    {
                        actions.push(TabAction::RestoreFromBackupFile);
                    }
                    if primary_btn_enabled(ui, connected, "Take backup").clicked() {
                        actions.push(TabAction::TakeBackup);
                    }
                });
            });

            // Row 5: Export profile (only when a profile is selected)
            if let Some(prof_name) = editing {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(row_text_w);
                        ui.label(RichText::new(format!("Export {prof_name}")).strong().color(INK));
                        ui.label(
                            RichText::new("Saves this one profile to a file you can share.")
                                .color(INK_3)
                                .size(12.5),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Export profile...").clicked() {
                            actions.push(TabAction::ExportProfile(prof_name.to_string()));
                        }
                    });
                });
            }

            ui.separator();

            // Row 6: Factory reset
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(row_text_w);
                    ui.label(RichText::new("Restore factory settings").strong().color(INK));
                    ui.label(
                        RichText::new(
                            "Wipes the keyboard's onboard settings. A snapshot is written to backups/ first.",
                        )
                        .color(INK_3)
                        .size(12.5),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled_ui(connected, |ui| {
                        if danger_btn(ui, "Factory reset...").clicked() {
                            actions.push(TabAction::RequestFactoryReset);
                        }
                    });
                });
            });
        });
    });
}
