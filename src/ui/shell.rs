//! The frame around every page: the left navigation rail and the profile bar.

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2,
};

use crate::settings::get_start_at_login;
use crate::ui::app::OpenMadApp;
use crate::ui::state::{ConfirmPurpose, HudView, ModalState, Screen, Tab, TextPromptPurpose};
use crate::ui::tabs::other_settings;
use crate::ui::theme::{
    heading_font, mono, primary_btn_enabled, ACCENT, BORDER, DANGER, GOOD, INK, INK_3, NESTED_BG,
    ON_ACCENT, SIDEBAR_BG,
};

#[derive(Clone, Copy)]
enum Icon {
    Performance,
    Remap,
    Lighting,
    Advanced,
    Macros,
    Apps,
    Settings,
    Preferences,
    Firmware,
}

const NAV: [(Option<Tab>, Icon, &str); 7] = [
    (Some(Tab::Performance), Icon::Performance, "Performance"),
    (Some(Tab::ChangeKeySetting), Icon::Remap, "Remap"),
    (Some(Tab::LightingSetting), Icon::Lighting, "Lighting"),
    (Some(Tab::AdvancedKey), Icon::Advanced, "Advanced"),
    (None, Icon::Macros, "Macros"),
    (Some(Tab::AppTrigger), Icon::Apps, "App Link"),
    (Some(Tab::OtherSettings), Icon::Settings, "Device"),
];

pub fn page_title(view: HudView, tab: Tab) -> &'static str {
    if view == HudView::Macros {
        return "Macros";
    }
    match tab {
        Tab::Performance => "Performance",
        Tab::ChangeKeySetting => "Remap",
        Tab::LightingSetting => "RGB / Lighting",
        Tab::AdvancedKey => "Advanced Keys",
        Tab::AppTrigger => "App Link",
        Tab::OtherSettings => "Device",
    }
}

fn paint_icon(p: &egui::Painter, c: Pos2, icon: Icon, color: Color32) {
    let s = Stroke::new(1.6_f32, color);
    let at = |x: f32, y: f32| Pos2::new(c.x + x, c.y + y);
    let outline = |rect: Rect, round: u8| {
        p.rect_stroke(rect, CornerRadius::same(round), s, egui::StrokeKind::Middle);
    };
    match icon {
        Icon::Performance => {
            for (x, h) in [(-7.0, 7.0), (0.0, 12.0), (7.0, 17.0)] {
                p.rect_filled(
                    Rect::from_min_max(at(x - 2.0, 8.5 - h), at(x + 2.0, 8.5)),
                    CornerRadius::same(1),
                    color,
                );
            }
        }
        Icon::Remap => {
            outline(Rect::from_center_size(c, Vec2::new(19.0, 17.0)), 3);
            outline(
                Rect::from_center_size(at(0.0, -1.5), Vec2::new(11.0, 8.0)),
                1,
            );
        }
        Icon::Lighting => {
            p.circle_stroke(c, 4.0, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::angled(a);
                p.line_segment([c + dir * 7.0, c + dir * 10.0], s);
            }
        }
        Icon::Advanced => {
            for dy in [-3.5_f32, 3.5] {
                p.add(Shape::closed_line(
                    vec![
                        at(0.0, dy - 5.0),
                        at(9.0, dy),
                        at(0.0, dy + 5.0),
                        at(-9.0, dy),
                    ],
                    s,
                ));
            }
        }
        Icon::Macros => {
            p.circle_stroke(c, 9.0, s);
            p.add(Shape::convex_polygon(
                vec![at(-2.5, -4.5), at(5.0, 0.0), at(-2.5, 4.5)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Apps => {
            outline(Rect::from_center_size(c, Vec2::new(19.0, 16.0)), 2);
            p.line_segment([at(-9.5, -3.0), at(9.5, -3.0)], s);
        }
        Icon::Settings => {
            for (y, knob) in [(-6.0, 3.0), (0.0, -4.0), (6.0, 1.0)] {
                p.line_segment([at(-9.0, y), at(9.0, y)], s);
                p.circle_filled(at(knob, y), 2.6, color);
            }
        }
        Icon::Preferences => {
            p.circle_stroke(c, 3.0, s);
            p.circle_stroke(c, 7.0, s);
            for i in 0..6 {
                let dir = Vec2::angled(i as f32 * std::f32::consts::TAU / 6.0);
                p.line_segment([c + dir * 7.0, c + dir * 10.0], s);
            }
        }
        Icon::Firmware => {
            outline(Rect::from_center_size(c, Vec2::splat(12.0)), 2);
            for d in [-3.0_f32, 3.0] {
                p.line_segment([at(d, -9.0), at(d, -6.0)], s);
                p.line_segment([at(d, 6.0), at(d, 9.0)], s);
                p.line_segment([at(-9.0, d), at(-6.0, d)], s);
                p.line_segment([at(6.0, d), at(9.0, d)], s);
            }
        }
    }
}

fn rail_item(ui: &mut egui::Ui, icon: Icon, label: &str, on: bool) -> egui::Response {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::click());
    let p = ui.painter();
    if on {
        p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(0x2B, 0x26, 0x16));
        p.rect_stroke(
            rect,
            CornerRadius::same(6),
            Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.55)),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(6), NESTED_BG);
    }
    let color = if on {
        ACCENT
    } else if resp.hovered() {
        INK
    } else {
        INK_3
    };
    paint_icon(
        p,
        Pos2::new(rect.center().x, rect.top() + 19.0),
        icon,
        color,
    );
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 6.0),
        Align2::CENTER_BOTTOM,
        label,
        FontId::proportional(10.5),
        if on { INK } else { color },
    );
    resp
}

impl OpenMadApp {
    fn select_tab(&mut self, t: Tab) {
        self.hud_view = HudView::Equipment;
        self.tab = t;
        self.sel.clear();
        self.adv_edit = None;
        self.adv_slot = None;
        self.macro_draft.recording = false;
        self.macro_draft.last_rec_at = None;
        self.macro_draft.rec_modifiers = egui::Modifiers::NONE;
        if t == Tab::AppTrigger {
            self.refresh_processes();
        }
        if t != Tab::Performance {
            self.sampler.set_focus(None);
        }
    }

    fn select_macros(&mut self) {
        if self.hud_view == HudView::Macros {
            return;
        }
        self.tab_before_macros = self.tab;
        if !self.macro_draft.dirty {
            self.macro_draft.steps = self
                .config
                .as_ref()
                .and_then(|c| c.macros.get(self.macro_draft.selected_slot))
                .cloned()
                .unwrap_or_default();
        }
        self.hud_view = HudView::Macros;
        self.sel.clear();
        self.adv_edit = None;
        self.adv_slot = None;
        self.sampler.set_focus(None);
    }

    pub(crate) fn draw_nav_rail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("openmad_rail")
            .exact_width(84.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR_BG)
                    .inner_margin(egui::Margin::symmetric(6, 10)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.vertical_centered(|ui| {
                    let home = match self.icon_tex {
                        Some(ref tex) => ui.add(
                            egui::ImageButton::new((tex.id(), Vec2::splat(34.0))).frame(false),
                        ),
                        None => ui.button("Home"),
                    };
                    if home.on_hover_text("Back to the start page").clicked() {
                        self.screen = Screen::Home;
                    }
                });
                ui.add_space(8.0);

                for (target, icon, label) in NAV {
                    if self.hide_lighting && target == Some(Tab::LightingSetting) {
                        continue;
                    }
                    let on = match target {
                        Some(t) => self.hud_view == HudView::Equipment && self.tab == t,
                        None => self.hud_view == HudView::Macros,
                    };
                    if rail_item(ui, icon, label, on).clicked() && !on {
                        match target {
                            Some(t) => self.select_tab(t),
                            None => self.select_macros(),
                        }
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if rail_item(ui, Icon::Preferences, "App", false)
                        .on_hover_text("App preferences and profile export")
                        .clicked()
                    {
                        self.modal = ModalState::Settings {
                            start_at_login: get_start_at_login(),
                            hide_lighting: self.hide_lighting,
                            close_to_tray: self.close_to_tray,
                        };
                    }
                    if rail_item(ui, Icon::Firmware, "Firmware", false)
                        .on_hover_text(
                            "Flashing is not implemented here. Opens the official configurator.",
                        )
                        .clicked()
                    {
                        let _ = open::that(other_settings::FIRMWARE_URL);
                    }
                });
            });
    }

    pub(crate) fn draw_profile_bar(&mut self, ctx: &egui::Context) {
        let mut pending_open_profile: Option<String> = None;

        egui::TopBottomPanel::top("openmad_profiles")
            .exact_height(52.0)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR_BG)
                    .inner_margin(egui::Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.profile_bar_controls(ui);
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        egui::ScrollArea::horizontal()
                            .id_salt("profile_pills")
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    pending_open_profile = self.profile_pills(ui);
                                });
                            });
                    });
                });
            });

        if let Some(name) = pending_open_profile {
            self.open_profile(&name, true);
        }
    }

    /// Returns the profile the user picked, if any.
    fn profile_pills(&mut self, ui: &mut egui::Ui) -> Option<String> {
        let mut picked = None;
        for p in &self.profiles {
            let active = self.editing_name.as_deref() == Some(&p.name);
            let on_board = self.onboard.profile.as_deref() == Some(&p.name);
            let is_default = self.default_profile == p.name;
            let ink = if active { ON_ACCENT } else { INK };
            let tag_ink = if active { ON_ACCENT } else { INK_3 };

            let mut job = LayoutJob::default();
            job.append(&p.name, 0.0, TextFormat::simple(heading_font(13.0), ink));
            for (show, tag) in [(on_board, "BOARD"), (is_default, "DEFAULT")] {
                if show {
                    job.append(
                        tag,
                        8.0,
                        TextFormat {
                            font_id: FontId::monospace(9.0),
                            color: tag_ink,
                            valign: egui::Align::Center,
                            ..Default::default()
                        },
                    );
                }
            }

            let resp = ui.add(
                egui::Button::new(job)
                    .fill(if active { ACCENT } else { NESTED_BG })
                    .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(72.0, 30.0)),
            );
            if resp.clicked() {
                picked = Some(p.name.clone());
            }

            resp.context_menu(|ui| {
                if ui.button("Rename...").clicked() {
                    self.modal = ModalState::AskText {
                        title: "Rename profile".into(),
                        label: "New name".into(),
                        value: p.name.clone(),
                        ok_label: "Rename".into(),
                        purpose: TextPromptPurpose::RenameProfile(p.name.clone()),
                    };
                    ui.close_menu();
                }
                if ui.button("Duplicate...").clicked() {
                    self.modal = ModalState::AskText {
                        title: "Duplicate profile".into(),
                        label: "Name for the copy".into(),
                        value: format!("{} copy", p.name),
                        ok_label: "Duplicate".into(),
                        purpose: TextPromptPurpose::DuplicateProfile(p.name.clone()),
                    };
                    ui.close_menu();
                }
                if ui.button(RichText::new("Delete...").color(DANGER)).clicked() {
                    self.modal = ModalState::AskConfirm {
                        title: "Delete profile".into(),
                        body: format!(
                            "{} will be removed permanently. Its settings stay on the keyboard until another profile is applied.",
                            p.name
                        ),
                        ok_label: "Delete".into(),
                        danger: true,
                        purpose: ConfirmPurpose::DeleteProfile(p.name.clone()),
                    };
                    ui.close_menu();
                }
            });
        }

        if ui
            .add(egui::Button::new("+").min_size(Vec2::splat(30.0)))
            .on_hover_text("New profile")
            .clicked()
        {
            self.modal = ModalState::AskText {
                title: "New profile".into(),
                label: "Name".into(),
                value: String::new(),
                ok_label: "Create".into(),
                purpose: TextPromptPurpose::NewProfile,
            };
        }
        picked
    }

    /// Right-hand side of the profile bar, laid out right to left.
    fn profile_bar_controls(&mut self, ui: &mut egui::Ui) {
        let has_profile = self.editing_name.is_some();
        let save_tip = if has_profile {
            "Save selected profile to keyboard onboard memory"
        } else {
            "Select or create a profile first"
        };
        if primary_btn_enabled(ui, has_profile, "Save to keyboard")
            .on_hover_text(save_tip)
            .on_disabled_hover_text(save_tip)
            .clicked()
        {
            if let Some(ref name) = self.editing_name {
                self.modal = ModalState::AskConfirm {
                    title: "Save to keyboard".into(),
                    body: format!(
                        "Save \"{name}\" into the keyboard's onboard memory?\n\nThis is what the keyboard uses on its own with this app closed. It costs one flash write cycle."
                    ),
                    ok_label: "Save onboard".into(),
                    danger: false,
                    purpose: ConfirmPurpose::SaveOnboard(name.clone()),
                };
            }
        }
        if ui
            .button("Import")
            .on_hover_text("Import a profile from a file")
            .clicked()
        {
            self.import_profiles();
        }

        let enabled = self.switcher.status().enabled;
        if ui
            .add(
                egui::Button::new(
                    RichText::new(if enabled {
                        "Auto-switch on"
                    } else {
                        "Auto-switch off"
                    })
                    .color(if enabled { ACCENT } else { INK_3 }),
                )
                .stroke(Stroke::new(1.0_f32, if enabled { ACCENT } else { BORDER })),
            )
            .on_hover_text("Toggle automatic foreground app profile switching")
            .clicked()
        {
            self.switcher.set_enabled(!enabled);
        }

        // Fixed-width telemetry badge: how fast the app is reading key travel.
        let connected = self.snapshot.connected;
        egui::Frame::new()
            .fill(NESTED_BG)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                // `horizontal` keeps the badge to its own width.
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(
                        dot.center(),
                        3.5,
                        if connected { GOOD } else { INK_3 },
                    );
                    let text = if connected && self.snapshot.sample_hz > 0.0 {
                        format!("{:>4.0} Hz", self.snapshot.sample_hz)
                    } else if connected {
                        "   idle".into()
                    } else {
                        "offline".into()
                    };
                    ui.label(mono(text, 11.5).color(if connected { INK } else { INK_3 }));
                });
            })
            .response
            .on_hover_text("Live sampling rate of key travel (not the USB polling rate)");
    }
}
