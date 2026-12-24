//! Wootility-inspired look: matte charcoal surfaces, 1px borders, an electric
//! yellow accent, cyan/green telemetry and monospace millimetre readouts.

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke,
    TextStyle, Vec2,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};

// Surfaces
pub const BG: Color32 = Color32::from_rgb(0x12, 0x13, 0x16);
pub const PANEL_BG: Color32 = Color32::from_rgb(0x1A, 0x1C, 0x21);
pub const NESTED_BG: Color32 = Color32::from_rgb(0x22, 0x25, 0x2C);
pub const SIDEBAR_BG: Color32 = Color32::from_rgb(0x16, 0x17, 0x1B);
pub const BORDER: Color32 = Color32::from_rgb(0x2E, 0x32, 0x3B);
pub const BORDER_HI: Color32 = Color32::from_rgb(0x45, 0x4B, 0x58);

// Keycaps
pub const KEYCAP: Color32 = Color32::from_rgb(0x24, 0x27, 0x2F);
pub const KEYCAP_BEVEL: Color32 = Color32::from_rgb(0x34, 0x38, 0x44);

// Text
pub const INK: Color32 = Color32::from_rgb(0xF8, 0xFA, 0xFC);
pub const INK_2: Color32 = Color32::from_rgb(0xC3, 0xCD, 0xDA);
pub const INK_3: Color32 = Color32::from_rgb(0x94, 0xA3, 0xB8);

// Accents
pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0xCC, 0x00);
#[allow(dead_code)]
pub const ACCENT_HI: Color32 = Color32::from_rgb(0xF5, 0xB8, 0x00);
/// Text drawn on top of an `ACCENT` fill.
pub const ON_ACCENT: Color32 = BG;
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x4A, 0x3E, 0x10);
pub const CYAN: Color32 = Color32::from_rgb(0x00, 0xD1, 0xFF);
pub const GOOD: Color32 = Color32::from_rgb(0x22, 0xC5, 0x5E);
pub const WARN: Color32 = Color32::from_rgb(0xFB, 0x92, 0x3C);
pub const DANGER: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);

pub const RADIUS_PANEL: u8 = 8;
pub const RADIUS_CONTROL: u8 = 5;

pub const LAYER_NAMES: [&str; 4] = ["Win Base", "Win Fn", "Mac Base", "Mac Fn"];

const HEADING_FAMILY: &str = "heading";

pub fn heading_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(HEADING_FAMILY.into()))
}

/// Section title in the heading face.
pub fn heading(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(heading_font(size)).color(INK)
}

/// Standard section heading (15pt heading face).
pub fn section_heading(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(heading(text, 15.0));
}

/// Monospace text, so live numbers do not jitter.
pub fn mono(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::monospace(size))
}

/// Folders searched for fonts, most specific first: next to the app, then the
/// user's installed fonts, then Windows.
fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
    {
        dirs.push(dir.join("fonts"));
    }
    dirs.push(PathBuf::from("assets").join("fonts"));
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join("Microsoft\\Windows\\Fonts"));
    }
    dirs.push(PathBuf::from("C:\\Windows\\Fonts"));
    dirs
}

/// Registers the first of `files` that exists and puts it at the front of `family`.
fn prefer_font(fonts: &mut FontDefinitions, family: FontFamily, files: &[&str]) {
    let dirs = font_dirs();
    for file in files {
        for dir in &dirs {
            if let Ok(bytes) = std::fs::read(dir.join(file)) {
                fonts
                    .font_data
                    .insert((*file).to_owned(), FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, (*file).to_owned());
                return;
            }
        }
    }
}

fn load_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    prefer_font(
        &mut fonts,
        FontFamily::Proportional,
        &[
            "Inter-Regular.ttf",
            "Inter-Regular.otf",
            "SpaceGrotesk-Regular.ttf",
            "segoeui.ttf",
        ],
    );
    prefer_font(
        &mut fonts,
        FontFamily::Monospace,
        &[
            "JetBrainsMono-Regular.ttf",
            "CascadiaMono.ttf",
            "consola.ttf",
        ],
    );
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\seguisym.ttf") {
        fonts
            .font_data
            .insert("symbols".to_owned(), FontData::from_owned(bytes).into());
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push("symbols".to_owned());
        }
    }

    // The heading family must always exist, so start it from the body face.
    let body = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let heading_family = FontFamily::Name(HEADING_FAMILY.into());
    fonts.families.insert(heading_family.clone(), body);
    prefer_font(
        &mut fonts,
        heading_family,
        &[
            "Inter-SemiBold.ttf",
            "SpaceGrotesk-SemiBold.ttf",
            "seguisb.ttf",
        ],
    );

    ctx.set_fonts(fonts);
}

fn visuals() -> egui::Visuals {
    let mut vis = egui::Visuals::dark();
    vis.panel_fill = BG;
    vis.window_fill = BG;
    vis.faint_bg_color = PANEL_BG;
    vis.extreme_bg_color = NESTED_BG;
    vis.code_bg_color = NESTED_BG;
    vis.hyperlink_color = CYAN;
    vis.warn_fg_color = WARN;
    vis.error_fg_color = DANGER;
    // Selection stays dim so highlighted text remains readable; primary buttons
    // and sliders opt in to the solid accent themselves.
    vis.selection.bg_fill = ACCENT_DIM;
    vis.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    vis.window_stroke = Stroke::new(1.0_f32, BORDER);
    vis.window_corner_radius = CornerRadius::same(RADIUS_PANEL);
    vis.menu_corner_radius = CornerRadius::same(6);
    vis.slider_trailing_fill = true;
    vis.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.55 };

    let radius = CornerRadius::same(RADIUS_CONTROL);
    let set = |w: &mut egui::style::WidgetVisuals, fill: Color32, border: Color32, ink: Color32| {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0_f32, border);
        w.fg_stroke = Stroke::new(1.0_f32, ink);
        w.corner_radius = radius;
        w.expansion = 0.0;
    };
    set(&mut vis.widgets.noninteractive, PANEL_BG, BORDER, INK_2);
    set(&mut vis.widgets.inactive, NESTED_BG, BORDER, INK);
    set(&mut vis.widgets.hovered, KEYCAP_BEVEL, BORDER_HI, INK);
    // `active.fg_stroke` is also egui's "strong" text colour, so it stays light.
    set(&mut vis.widgets.active, ACCENT_DIM, ACCENT, INK);
    set(&mut vis.widgets.open, NESTED_BG, BORDER_HI, INK);
    vis
}

pub fn apply_theme(ctx: &egui::Context) {
    load_fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals(visuals());

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(11.0, 5.0);
    style.spacing.interact_size = Vec2::new(36.0, 28.0);
    style.spacing.window_margin = egui::Margin::same(14);
    style.spacing.slider_width = 180.0;
    style.spacing.slider_rail_height = 5.0;
    style
        .text_styles
        .insert(TextStyle::Heading, heading_font(19.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(13.5));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(13.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(10.5));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(12.5));
    style.drag_value_text_style = TextStyle::Monospace;
    ctx.set_style(style);
}

pub fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL_BG)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(RADIUS_PANEL))
        .inner_margin(egui::Margin::same(16))
}

pub fn subpanel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(NESTED_BG)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(12))
}

pub fn primary_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    primary_btn_enabled(ui, true, label)
}

pub fn primary_btn_enabled(ui: &mut egui::Ui, enabled: bool, label: &str) -> egui::Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(
            RichText::new(label)
                .font(heading_font(13.0))
                .color(ON_ACCENT),
        )
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(RADIUS_CONTROL))
        .min_size(Vec2::new(0.0, 32.0)),
    )
}

pub fn segment_btn(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let text = if selected {
        RichText::new(label)
            .font(heading_font(12.5))
            .color(ON_ACCENT)
    } else {
        RichText::new(label).size(12.5).color(INK_2)
    };
    let fill = if selected { ACCENT } else { NESTED_BG };
    let stroke = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, BORDER)
    };
    ui.add(
        egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn danger_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(DANGER))
            .fill(Color32::from_rgba_unmultiplied(248, 113, 113, 24))
            .stroke(Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(248, 113, 113, 130),
            ))
            .corner_radius(CornerRadius::same(RADIUS_CONTROL))
            .min_size(Vec2::new(0.0, 32.0)),
    )
}

/// A slider with the solid accent as its filled part.
pub fn accent_slider(ui: &mut egui::Ui, slider: egui::Slider<'_>) -> egui::Response {
    ui.scope(|ui| {
        ui.visuals_mut().selection.bg_fill = ACCENT;
        // The empty rail must show on both card shades.
        ui.visuals_mut().widgets.inactive.bg_fill = BORDER_HI;
        ui.add(slider)
    })
    .inner
}

pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(40.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let track = egui::lerp(
            egui::Rgba::from(KEYCAP_BEVEL)..=egui::Rgba::from(ACCENT),
            how_on,
        );
        let radius = CornerRadius::same(RADIUS_CONTROL);
        ui.painter().rect_filled(rect, radius, Color32::from(track));
        let side = rect.height() - 6.0;
        let knob_x = egui::lerp(
            (rect.left() + 3.0 + side / 2.0)..=(rect.right() - 3.0 - side / 2.0),
            how_on,
        );
        ui.painter().rect_filled(
            egui::Rect::from_center_size(egui::pos2(knob_x, rect.center().y), Vec2::splat(side)),
            CornerRadius::same(3),
            if *on { ON_ACCENT } else { INK },
        );
    }
    response
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub is_error: bool,
    pub expires_at: Instant,
}

#[derive(Default)]
pub struct ToastQueue {
    items: Vec<Toast>,
}

impl ToastQueue {
    pub fn push(&mut self, msg: impl Into<String>, is_error: bool) {
        self.items.push(Toast {
            message: msg.into(),
            is_error,
            expires_at: Instant::now() + Duration::from_secs(4),
        });
        if self.items.len() > 5 {
            self.items.remove(0);
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.items.retain(|t| t.expires_at > now);
        let Some(next) = self.items.iter().map(|t| t.expires_at).min() else {
            return;
        };
        ctx.request_repaint_after(next - now);
        egui::Area::new(egui::Id::new("toast_area"))
            .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                    for t in &self.items {
                        let accent = if t.is_error { DANGER } else { ACCENT };
                        let text_col = if t.is_error { DANGER } else { INK };
                        egui::Frame::new()
                            .fill(NESTED_BG)
                            .stroke(Stroke::new(
                                1.0_f32,
                                if t.is_error { DANGER } else { BORDER_HI },
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) = ui.allocate_exact_size(
                                        Vec2::splat(8.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(dot_rect.center(), 3.5, accent);
                                    ui.label(RichText::new(&t.message).color(text_col).size(13.0));
                                });
                            });
                    }
                });
            });
    }
}
