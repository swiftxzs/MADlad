use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use crate::features::MacroStep;
use crate::keycodes::{kc_title, EXPAND_KEYS, RGB_KEYS, SIDE_KEYS, SYSTEM_KEYS};
use crate::ui::theme::{subpanel_frame, ACCENT, BORDER, INK_3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickCategory {
    KeyboardKey,
    System,
    Expand,
    MacroKey,
    LightEffect,
}

fn is_nano_board(board_name: &str, product_string: Option<&str>) -> bool {
    let matches = |s: &str| {
        let upper = s.to_ascii_uppercase();
        upper.contains("NANO68") || upper.contains("NANO 68")
    };
    matches(board_name) || product_string.is_some_and(matches)
}

#[derive(Clone, Copy)]
enum PkCell {
    Key(&'static str, u16, f32),
    Gap(f32),
}

const MAIN_ROWS: &[&[PkCell]] = &[
    &[
        PkCell::Key("Esc", 0x29, 1.0),
        PkCell::Gap(1.0),
        PkCell::Key("F1", 0x3A, 1.0),
        PkCell::Key("F2", 0x3B, 1.0),
        PkCell::Key("F3", 0x3C, 1.0),
        PkCell::Key("F4", 0x3D, 1.0),
        PkCell::Gap(0.5),
        PkCell::Key("F5", 0x3E, 1.0),
        PkCell::Key("F6", 0x3F, 1.0),
        PkCell::Key("F7", 0x40, 1.0),
        PkCell::Key("F8", 0x41, 1.0),
        PkCell::Gap(0.5),
        PkCell::Key("F9", 0x42, 1.0),
        PkCell::Key("F10", 0x43, 1.0),
        PkCell::Key("F11", 0x44, 1.0),
        PkCell::Key("F12", 0x45, 1.0),
    ],
    &[
        PkCell::Key("`", 0x35, 1.0),
        PkCell::Key("1", 0x1E, 1.0),
        PkCell::Key("2", 0x1F, 1.0),
        PkCell::Key("3", 0x20, 1.0),
        PkCell::Key("4", 0x21, 1.0),
        PkCell::Key("5", 0x22, 1.0),
        PkCell::Key("6", 0x23, 1.0),
        PkCell::Key("7", 0x24, 1.0),
        PkCell::Key("8", 0x25, 1.0),
        PkCell::Key("9", 0x26, 1.0),
        PkCell::Key("0", 0x27, 1.0),
        PkCell::Key("-", 0x2D, 1.0),
        PkCell::Key("=", 0x2E, 1.0),
        PkCell::Key("Backspace", 0x2A, 2.0),
    ],
    &[
        PkCell::Key("Tab", 0x2B, 1.5),
        PkCell::Key("Q", 0x14, 1.0),
        PkCell::Key("W", 0x1A, 1.0),
        PkCell::Key("E", 0x08, 1.0),
        PkCell::Key("R", 0x15, 1.0),
        PkCell::Key("T", 0x17, 1.0),
        PkCell::Key("Y", 0x1C, 1.0),
        PkCell::Key("U", 0x18, 1.0),
        PkCell::Key("I", 0x0C, 1.0),
        PkCell::Key("O", 0x12, 1.0),
        PkCell::Key("P", 0x13, 1.0),
        PkCell::Key("[", 0x2F, 1.0),
        PkCell::Key("]", 0x30, 1.0),
        PkCell::Key("\\", 0x31, 1.5),
    ],
    &[
        PkCell::Key("Caps", 0x39, 1.75),
        PkCell::Key("A", 0x04, 1.0),
        PkCell::Key("S", 0x16, 1.0),
        PkCell::Key("D", 0x07, 1.0),
        PkCell::Key("F", 0x09, 1.0),
        PkCell::Key("G", 0x0A, 1.0),
        PkCell::Key("H", 0x0B, 1.0),
        PkCell::Key("J", 0x0D, 1.0),
        PkCell::Key("K", 0x0E, 1.0),
        PkCell::Key("L", 0x0F, 1.0),
        PkCell::Key(";", 0x33, 1.0),
        PkCell::Key("'", 0x34, 1.0),
        PkCell::Key("Enter", 0x28, 2.25),
    ],
    &[
        PkCell::Key("Shift", 0xE1, 2.25),
        PkCell::Key("Z", 0x1D, 1.0),
        PkCell::Key("X", 0x1B, 1.0),
        PkCell::Key("C", 0x06, 1.0),
        PkCell::Key("V", 0x19, 1.0),
        PkCell::Key("B", 0x05, 1.0),
        PkCell::Key("N", 0x11, 1.0),
        PkCell::Key("M", 0x10, 1.0),
        PkCell::Key(",", 0x36, 1.0),
        PkCell::Key(".", 0x37, 1.0),
        PkCell::Key("/", 0x38, 1.0),
        PkCell::Key("Shift", 0xE5, 2.75),
    ],
    &[
        PkCell::Key("CTRL", 0xE0, 1.25),
        PkCell::Key("WIN", 0xE3, 1.25),
        PkCell::Key("ALT", 0xE2, 1.25),
        PkCell::Key("SPACE", 0x2C, 6.25),
        PkCell::Key("ALT", 0xE6, 1.25),
        PkCell::Key("WIN", 0xE7, 1.25),
        PkCell::Key("MENU", 0x65, 1.25),
        PkCell::Key("CTRL", 0xE4, 1.25),
    ],
];

const NAV_ROWS: &[&[PkCell]] = &[
    &[
        PkCell::Key("PRTSC", 0x46, 1.0),
        PkCell::Key("SCRLK", 0x47, 1.0),
        PkCell::Key("PAUSE", 0x48, 1.0),
    ],
    &[
        PkCell::Key("INS", 0x49, 1.0),
        PkCell::Key("HOME", 0x4A, 1.0),
        PkCell::Key("PGUP", 0x4B, 1.0),
    ],
    &[
        PkCell::Key("DEL", 0x4C, 1.0),
        PkCell::Key("END", 0x4D, 1.0),
        PkCell::Key("PGDN", 0x4E, 1.0),
    ],
    &[],
    &[
        PkCell::Gap(1.0),
        PkCell::Key("Up", 0x52, 1.0),
        PkCell::Gap(1.0),
    ],
    &[
        PkCell::Key("Left", 0x50, 1.0),
        PkCell::Key("Down", 0x51, 1.0),
        PkCell::Key("Right", 0x4F, 1.0),
    ],
];

fn pk_button(
    ui: &mut egui::Ui,
    rect: Rect,
    lbl: &str,
    kc: u16,
    id_salt: (&str, usize, usize),
) -> bool {
    let resp = ui.interact(rect, ui.id().with(id_salt), Sense::click());
    let bg = if resp.hovered() {
        ACCENT
    } else {
        crate::ui::theme::KEYCAP
    };
    let fg = if resp.hovered() {
        crate::ui::theme::ON_ACCENT
    } else {
        crate::ui::theme::INK_2
    };
    let border = if resp.hovered() {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, BORDER)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(5),
        border,
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        lbl,
        FontId::proportional(10.5),
        fg,
    );
    let clicked = resp.clicked();
    if resp.hovered() {
        resp.on_hover_text(kc_title(kc));
    }
    clicked
}

pub fn draw_100_picker(ui: &mut egui::Ui) -> Option<u16> {
    let mut picked = None;
    let avail = ui.available_width() - 28.0;
    let u = (avail / 23.0).clamp(28.0, 44.0);
    let gap = 4.0;
    let key_h = (u * 0.86).max(28.0);
    let row_step = key_h + gap;

    subpanel_frame().show(ui, |ui| {
        egui::ScrollArea::horizontal().show(ui, |ui| {
            let main_w = 15.0 * u;
            let nav_w = 3.0 * u;
            let np_w = 4.0 * u;
            let block_gap = 18.0;
            let total_w = main_w + block_gap + nav_w + block_gap + np_w;
            let total_h = 6.0 * row_step - gap;

            let (full, _) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::hover());

            // Main block
            for (ri, row) in MAIN_ROWS.iter().enumerate() {
                let mut x = full.min.x;
                let y = full.min.y + ri as f32 * row_step;
                for (ci, cell) in row.iter().enumerate() {
                    match *cell {
                        PkCell::Gap(w) => x += w * u,
                        PkCell::Key(lbl, kc, w) => {
                            let r =
                                Rect::from_min_size(Pos2::new(x, y), Vec2::new(w * u - gap, key_h));
                            if pk_button(ui, r, lbl, kc, ("pk_main", ri, ci)) {
                                picked = Some(kc);
                            }
                            x += w * u;
                        }
                    }
                }
            }

            // Nav block
            let nav_x0 = full.min.x + main_w + block_gap;
            for (ri, row) in NAV_ROWS.iter().enumerate() {
                let mut x = nav_x0;
                let y = full.min.y + ri as f32 * row_step;
                for (ci, cell) in row.iter().enumerate() {
                    match *cell {
                        PkCell::Gap(w) => x += w * u,
                        PkCell::Key(lbl, kc, w) => {
                            let r =
                                Rect::from_min_size(Pos2::new(x, y), Vec2::new(w * u - gap, key_h));
                            if pk_button(ui, r, lbl, kc, ("pk_nav", ri, ci)) {
                                picked = Some(kc);
                            }
                            x += w * u;
                        }
                    }
                }
            }

            // Numpad block (rows 1..=5 aligned with row 1..5 of main)
            let np_x0 = nav_x0 + nav_w + block_gap;
            let np_y0 = full.min.y + row_step;
            let np_items: &[(&str, u16, usize, usize, f32, f32)] = &[
                ("LOCK", 0x53, 0, 0, 1.0, 1.0),
                ("/", 0x54, 0, 1, 1.0, 1.0),
                ("*", 0x55, 0, 2, 1.0, 1.0),
                ("-", 0x56, 0, 3, 1.0, 1.0),
                ("7", 0x5F, 1, 0, 1.0, 1.0),
                ("8", 0x60, 1, 1, 1.0, 1.0),
                ("9", 0x61, 1, 2, 1.0, 1.0),
                ("+", 0x57, 1, 3, 1.0, 2.0),
                ("4", 0x5C, 2, 0, 1.0, 1.0),
                ("5", 0x5D, 2, 1, 1.0, 1.0),
                ("6", 0x5E, 2, 2, 1.0, 1.0),
                ("1", 0x59, 3, 0, 1.0, 1.0),
                ("2", 0x5A, 3, 1, 1.0, 1.0),
                ("3", 0x5B, 3, 2, 1.0, 1.0),
                ("ENT", 0x58, 3, 3, 1.0, 2.0),
                ("0", 0x62, 4, 0, 2.0, 1.0),
                (".", 0x63, 4, 2, 1.0, 1.0),
            ];
            for (idx, &(lbl, kc, r, c, wu, hu)) in np_items.iter().enumerate() {
                let rx = np_x0 + c as f32 * u;
                let ry = np_y0 + r as f32 * row_step;
                let rw = wu * u - gap;
                let rh = hu * key_h + (hu - 1.0) * gap;
                let rect = Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, rh));
                if pk_button(ui, rect, lbl, kc, ("pk_np", idx, 0)) {
                    picked = Some(kc);
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("ISO keys:").color(INK_3).size(11.5));
            for (lbl, kc) in [("ISO \\", 0x64u16), ("ISO #", 0x32u16)] {
                if ui
                    .add_sized([54.0, 26.0], egui::Button::new(lbl))
                    .on_hover_text(kc_title(kc))
                    .clicked()
                {
                    picked = Some(kc);
                }
            }
        });
    });

    picked
}

pub fn draw_categorized_picker(
    ui: &mut egui::Ui,
    category: &mut PickCategory,
    macros: &[Vec<MacroStep>],
    show_lighting: bool,
    board_name: &str,
    product_string: Option<&str>,
) -> Option<u16> {
    ui.horizontal_wrapped(|ui| {
        for (cat, title) in [
            (PickCategory::KeyboardKey, "Keyboard Key"),
            (PickCategory::System, "System"),
            (PickCategory::Expand, "Expand"),
            (PickCategory::MacroKey, "Macro Key"),
            (PickCategory::LightEffect, "Light Effect"),
        ] {
            if cat == PickCategory::LightEffect && !show_lighting {
                continue;
            }
            if crate::ui::theme::segment_btn(ui, title, *category == cat).clicked() {
                *category = cat;
            }
        }
    });

    ui.add_space(8.0);

    match *category {
        PickCategory::KeyboardKey => draw_100_picker(ui),
        PickCategory::System => {
            let mut picked = None;
            subpanel_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for sk in SYSTEM_KEYS {
                        if ui
                            .add_sized([58.0, 40.0], egui::Button::new(sk.short))
                            .on_hover_text(sk.title)
                            .clicked()
                        {
                            picked = Some(sk.keycode);
                        }
                    }
                });
            });
            picked
        }
        PickCategory::Expand => {
            let mut picked = None;
            subpanel_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for ek in EXPAND_KEYS {
                        if ui
                            .add_sized([68.0, 40.0], egui::Button::new(ek.short))
                            .on_hover_text(ek.title)
                            .clicked()
                        {
                            picked = Some(ek.keycode);
                        }
                    }
                });
            });
            picked
        }
        PickCategory::MacroKey => {
            let mut picked = None;
            subpanel_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for i in 0..16 {
                        let steps = macros.get(i).map(|v| v.len()).unwrap_or(0);
                        let tip = if steps > 0 {
                            format!("Macro M{} - {} step(s)", i + 1, steps)
                        } else {
                            format!("Macro M{} - empty", i + 1)
                        };
                        if ui
                            .add_sized([54.0, 40.0], egui::Button::new(format!("M{}", i + 1)))
                            .on_hover_text(tip)
                            .clicked()
                        {
                            picked = Some(0x7700 + i as u16);
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(
                        "Binds one of the 16 onboard macros to the selected key. Record them on the Macros tab.",
                    )
                    .color(INK_3)
                    .size(12.0),
                );
            });
            picked
        }
        PickCategory::LightEffect => {
            let mut picked = None;
            let show_side = is_nano_board(board_name, product_string);
            subpanel_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for rk in RGB_KEYS {
                        if ui
                            .add_sized([64.0, 40.0], egui::Button::new(rk.short))
                            .on_hover_text(rk.title)
                            .clicked()
                        {
                            picked = Some(rk.keycode);
                        }
                    }
                });
                if show_side {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Side lights (NANO68)")
                            .color(INK_3)
                            .size(12.0),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for sk in SIDE_KEYS {
                            if ui
                                .add_sized([64.0, 40.0], egui::Button::new(sk.short))
                                .on_hover_text(sk.title)
                                .clicked()
                            {
                                picked = Some(sk.keycode);
                            }
                        }
                    });
                }
            });
            picked
        }
    }
}
