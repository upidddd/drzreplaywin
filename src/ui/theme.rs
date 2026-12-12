use crate::fonts;
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub card: Color32,
    pub border: Color32,
    pub sep: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub hover: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub control_border: Color32,
    pub accent: Color32,
    pub accent_press: Color32,
    pub accent_text: Color32,
    pub track: Color32,
    pub banner: Color32,
    pub toast: Color32,
    pub toast_text: Color32,
    pub rec: Color32,
    pub thumb: Color32,
}

fn hex(s: &str) -> Color32 {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Palette {
    pub fn bw() -> Palette {
        Palette {
            dark: true,
            bg: hex("#000000"),
            card: hex("#000000"),
            border: hex("#333333"),
            sep: hex("#222222"),
            text: hex("#ffffff"),
            dim: hex("#777777"),
            hover: hex("#111111"),
            control: hex("#000000"),
            control_hover: hex("#111111"),
            control_border: hex("#555555"),
            accent: hex("#ffffff"),
            accent_press: hex("#bbbbbb"),
            accent_text: hex("#000000"),
            track: hex("#333333"),
            banner: hex("#111111"),
            toast: hex("#ffffff"),
            toast_text: hex("#000000"),
            rec: hex("#ffffff"),
            thumb: hex("#111111"),
        }
    }
}

pub const SEMIBOLD: &str = "semibold";

pub fn semibold() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts_def = FontDefinitions::default();
    let mono = fonts_def.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let (mut regular, mut bold) = (mono.clone(), mono);
    if let Some(r) = fonts::regular() {
        fonts_def.font_data.insert("regular".into(), Arc::new(FontData::from_owned(r)));
        regular.insert(0, "regular".into());
        bold.insert(0, "regular".into());
    }
    if let Some(b) = fonts::bold() {
        fonts_def.font_data.insert(SEMIBOLD.into(), Arc::new(FontData::from_owned(b)));
        bold.insert(0, SEMIBOLD.into());
    }
    fonts_def.families.insert(FontFamily::Proportional, regular);
    fonts_def.families.insert(FontFamily::Name(SEMIBOLD.into()), bold);
    ctx.set_fonts(fonts_def);
}

pub fn pt(p: f32) -> f32 {
    p * 4.0 / 3.0
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.bg;
    v.extreme_bg_color = p.control;
    v.faint_bg_color = p.card;
    v.override_text_color = Some(p.text);
    v.selection.bg_fill = p.accent;
    v.selection.stroke = egui::Stroke::new(1.0, p.accent_text);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border);
    v.window_stroke = egui::Stroke::new(1.0, p.control_border);
    v.window_corner_radius = egui::CornerRadius::ZERO;
    v.menu_corner_radius = egui::CornerRadius::ZERO;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = egui::CornerRadius::ZERO;
    }
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 6.0);
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.interaction.tooltip_delay = 0.4;
    });
}
