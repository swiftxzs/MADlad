use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};
use std::collections::BTreeSet;

use crate::sampler::DeviceIdentity;
use crate::ui::keyboard::{draw_board, BoardMode};
use crate::ui::theme::{panel_frame, primary_btn, ACCENT, GOOD, INK, INK_2, INK_3};

pub enum HomeAction {
    None,
    OpenConfigurator,
    Rescan,
}

pub fn draw_home(
    ui: &mut egui::Ui,
    identity: &DeviceIdentity,
) -> HomeAction {
    let mut action = HomeAction::None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);
            ui.label(crate::ui::theme::heading("openmad-rs", 34.0));
            ui.add_space(10.0);
            ui.label(
                RichText::new("Your keyboard, on your machine.")
                    .size(28.0)
                    .strong()
                    .color(INK),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "A native local driver for Madlions Hall-effect keyboards. Everything the official web tool does, plus named profiles and automatic switching when you change game — with no browser needed.",
                )
                .size(14.5)
                .color(INK_2),
            );
            ui.add_space(18.0);
        });

        let max_w = 980.0_f32.min(ui.available_width() - 24.0);
        ui.vertical_centered(|ui| {
            ui.set_max_width(max_w);

            panel_frame().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let dot_color = if identity.present { GOOD } else { crate::ui::theme::DANGER };
                    let title = if identity.present {
                        format!(
                            "{} connected",
                            identity.board.as_deref().unwrap_or("Keyboard")
                        )
                    } else if identity.bootloader {
                        "Keyboard is in bootloader mode".to_string()
                    } else {
                        "No Madlions keyboard detected".to_string()
                    };

                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(0, 0, 0, 90))
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(16, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot, _) =
                                    ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                                ui.painter().circle_filled(dot.center(), 4.5, dot_color);
                                ui.label(RichText::new(title).strong().color(INK).size(15.0));
                            });
                        });

                    ui.add_space(8.0);
                    let note = if identity.present {
                        if identity.verified_board {
                            "Raw HID config interface found on usage page 0xff60.".to_string()
                        } else if identity.known_board {
                            "Recognised, but not yet confirmed on this model - settings are read-only until it is. See Settings to help verify it.".to_string()
                        } else {
                            "This board is not in the supported list. It shares the vendor's config interface, so it opens read-only.".to_string()
                        }
                    } else if identity.bootloader {
                        "Unplug and replug it to return to normal operation.".to_string()
                    } else {
                        identity.reason.clone()
                    };
                    ui.label(RichText::new(note).color(INK_3).size(13.0));
                    ui.add_space(12.0);

                    egui::Grid::new("home_dev_info")
                        .num_columns(2)
                        .spacing([20.0, 6.0])
                        .show(ui, |ui| {
                            if identity.present {
                                ui.label(RichText::new("Board").color(INK_3));
                                ui.label(identity.board.as_deref().unwrap_or("-"));
                                ui.end_row();

                                ui.label(RichText::new("Matrix").color(INK_3));
                                ui.label(format!(
                                    "{} x {} ({} keys)",
                                    identity.rows, identity.cols, identity.total_keys
                                ));
                                ui.end_row();

                                ui.label(RichText::new("Product").color(INK_3));
                                ui.label(identity.product.as_deref().unwrap_or("-"));
                                ui.end_row();

                                ui.label(RichText::new("Manufacturer").color(INK_3));
                                ui.label(identity.manufacturer.as_deref().unwrap_or("-"));
                                ui.end_row();

                                ui.label(RichText::new("VID:PID").color(INK_3));
                                ui.label(format!(
                                    "{:#06x}:{:#06x}",
                                    identity.vendor_id, identity.product_id
                                ));
                                ui.end_row();
                            } else {
                                ui.label(RichText::new("Looking for").color(INK_3));
                                ui.label(format!(
                                    "{:#06x} ({} boards)",
                                    identity.vendor_id, identity.supported_boards
                                ));
                                ui.end_row();
                            }
                        });

                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let open_btn = ui.add_enabled(
                            identity.present,
                            egui::Button::new(
                                RichText::new("Open the configurator")
                                    .color(crate::ui::theme::ON_ACCENT)
                                    .strong(),
                            )
                            .fill(ACCENT)
                            .min_size(Vec2::new(175.0, 34.0)),
                        );
                        if open_btn.clicked() {
                            action = HomeAction::OpenConfigurator;
                        }
                        if ui
                            .add_sized([100.0, 34.0], egui::Button::new("Re-scan"))
                            .clicked()
                        {
                            action = HomeAction::Rescan;
                        }
                    });

                    ui.add_space(16.0);
                    let empty_sel = BTreeSet::new();
                    draw_board(
                        ui,
                        BoardMode::Keys,
                        None,
                        None,
                        None,
                        &empty_sel,
                        0,
                        true,
                        28.0,
                    );
                });
            });

            ui.add_space(12.0);
            ui.columns(3, |cols| {
                for (i, (title, body)) in [
                    (
                        "PROFILES THAT FOLLOW YOU",
                        "Bind a profile to one or more games. It loads when they take focus and falls back to your default when you close them.",
                    ),
                    (
                        "KIND TO YOUR KEYBOARD",
                        "Switching applies settings without writing to flash, so it costs none of the memory's limited write cycles. Only you decide when to save.",
                    ),
                    (
                        "NOTHING LEAVES YOUR PC",
                        "No account, no cloud, no browser, no telemetry. Profiles are plain JSON files you can read, back up and share.",
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    panel_frame().show(&mut cols[i], |ui| {
                        ui.label(RichText::new(title).size(11.0).strong().color(INK_3));
                        ui.add_space(6.0);
                        ui.label(RichText::new(body).size(12.5).color(INK_2));
                    });
                }
            });

            ui.add_space(12.0);
            panel_frame().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("FREE AND OPEN SOURCE").size(11.0).strong().color(INK_3));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Built by reverse-engineering the official configurator, and given away. If it saved you some trouble, you can buy the author a coffee.",
                        )
                        .color(INK_2)
                        .size(13.0),
                    );
                    ui.add_space(10.0);
                    if primary_btn(ui, "Support on Ko-fi (ko-fi.com/acciaw)").clicked() {
                        let _ = open::that("https://ko-fi.com/acciaw");
                    }
                });
            });

            ui.add_space(10.0);
            ui.label(
                RichText::new("openmad-rs is not affiliated with or endorsed by the manufacturer.")
                    .color(INK_3)
                    .size(12.0),
            );
            ui.add_space(16.0);
        });
    });

    action
}
