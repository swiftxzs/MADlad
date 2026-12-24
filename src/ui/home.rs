use egui::{RichText, Vec2};

use crate::sampler::DeviceIdentity;
use crate::ui::theme::{
    heading, mono, panel_frame, primary_btn_enabled, DANGER, GOOD, INK, INK_2, INK_3,
};

pub enum HomeAction {
    None,
    OpenConfigurator,
    Rescan,
}

pub fn draw_home(ui: &mut egui::Ui, identity: &DeviceIdentity) -> HomeAction {
    let mut action = HomeAction::None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        let max_w = 560.0_f32.min((ui.available_width() - 32.0).max(280.0));
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.set_max_width(max_w);

            panel_frame().show(ui, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    let dot_color = if identity.present { GOOD } else { DANGER };
                    let title = if identity.present {
                        identity
                            .board
                            .as_deref()
                            .unwrap_or("Madlions keyboard")
                            .to_string()
                    } else if identity.bootloader {
                        "Keyboard in bootloader mode".to_string()
                    } else {
                        "No keyboard detected".to_string()
                    };

                    ui.horizontal(|ui| {
                        let (dot, _) =
                            ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4.5, dot_color);
                        ui.label(heading(title, 20.0));
                    });

                    ui.add_space(4.0);
                    let note = if identity.present {
                        if identity.verified_board {
                            "Connected over raw HID (usage page 0xff60).".to_string()
                        } else if identity.known_board {
                            "Recognized model, read-only until verified. Open the Device tab to send a board report or enable writing."
                                .to_string()
                        } else {
                            "Unlisted Madlions board sharing the vendor HID interface (read-only). Open the Device tab to send a board report or enable writing."
                                .to_string()
                        }
                    } else if identity.bootloader {
                        "Unplug and replug the keyboard USB cable to return to normal mode."
                            .to_string()
                    } else {
                        identity.reason.clone()
                    };
                    ui.label(RichText::new(note).color(INK_2).size(13.0));

                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(10.0);

                    egui::Grid::new("home_dev_info")
                        .num_columns(2)
                        .spacing([24.0, 6.0])
                        .show(ui, |ui| {
                            if identity.present {
                                ui.label(RichText::new("Matrix").color(INK_3));
                                ui.label(
                                    mono(
                                        format!(
                                            "{}x{} ({} keys)",
                                            identity.rows, identity.cols, identity.total_keys
                                        ),
                                        12.5,
                                    )
                                    .color(INK),
                                );
                                ui.end_row();

                                ui.label(RichText::new("Product").color(INK_3));
                                ui.label(
                                    RichText::new(identity.product.as_deref().unwrap_or("-"))
                                        .color(INK),
                                );
                                ui.end_row();

                                ui.label(RichText::new("Manufacturer").color(INK_3));
                                ui.label(
                                    RichText::new(identity.manufacturer.as_deref().unwrap_or("-"))
                                        .color(INK),
                                );
                                ui.end_row();

                                ui.label(RichText::new("VID:PID").color(INK_3));
                                ui.label(
                                    mono(
                                        format!(
                                            "{:#06x}:{:#06x}",
                                            identity.vendor_id, identity.product_id
                                        ),
                                        12.5,
                                    )
                                    .color(INK),
                                );
                                ui.end_row();
                            } else {
                                ui.label(RichText::new("Vendor ID").color(INK_3));
                                ui.label(
                                    mono(
                                        format!(
                                            "{:#06x} ({} supported boards)",
                                            identity.vendor_id, identity.supported_boards
                                        ),
                                        12.5,
                                    )
                                    .color(INK),
                                );
                                ui.end_row();
                            }
                        });

                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        if primary_btn_enabled(ui, identity.present, "Open configurator").clicked()
                        {
                            action = HomeAction::OpenConfigurator;
                        }
                        if ui
                            .add_sized([92.0, 32.0], egui::Button::new("Re-scan"))
                            .clicked()
                        {
                            action = HomeAction::Rescan;
                        }
                    });
                });
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "MADlad {} · Local driver · Not affiliated with the manufacturer",
                        crate::version::app_identity().version
                    ))
                    .color(INK_3)
                    .size(11.5),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("GitHub").size(11.5).color(INK_2)).frame(false))
                        .clicked()
                    {
                        let _ = open::that(&crate::version::app_identity().url);
                    }
                });
            });
            ui.add_space(16.0);
        });
    });

    action
}
