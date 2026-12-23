//! Cores (azul-noite, esmeralda, vermelho e azul, como o FinanceFlow original), fontes e o estilo dos controles.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke};
use std::sync::Arc;

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    /// Campos, trilhos e fundos dentro de um cartão.
    pub field: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub green: Color32,
    pub red: Color32,
    pub blue: Color32,
    pub violet: Color32,
    pub amber: Color32,
}

/// Cores das fatias e barras dos gráficos.
pub const CHART: [Color32; 10] = [
    rgb(0x10B981), rgb(0x3B82F6), rgb(0xF59E0B), rgb(0xF43F5E), rgb(0x8B5CF6),
    rgb(0xEC4899), rgb(0x06B6D4), rgb(0x84CC16), rgb(0xF97316), rgb(0x6366F1),
];

impl Theme {
    pub fn new(dark: bool) -> Self {
        if dark {
            Theme {
                dark,
                bg: rgb(0x0E1420),
                sidebar: rgb(0x0A0F18),
                card: rgb(0x171F2E),
                field: rgb(0x0F1724),
                hover: rgb(0x222C3F),
                line: rgb(0x263145),
                text: rgb(0xEEF2F8),
                muted: rgb(0x8E9BB0),
                primary: rgb(0x059669),
                primary_hover: rgb(0x07A876),
                green: rgb(0x34D399),
                red: rgb(0xFB7185),
                blue: rgb(0x60A5FA),
                violet: rgb(0xA78BFA),
                amber: rgb(0xFBBF24),
            }
        } else {
            Theme {
                dark,
                bg: rgb(0xF3F5F9),
                sidebar: rgb(0xFFFFFF),
                card: rgb(0xFFFFFF),
                field: rgb(0xF3F5F9),
                hover: rgb(0xEAEEF5),
                line: rgb(0xE1E6EF),
                text: rgb(0x111827),
                muted: rgb(0x5F6B80),
                primary: rgb(0x059669),
                primary_hover: rgb(0x047857),
                green: rgb(0x047857),
                red: rgb(0xE11D48),
                blue: rgb(0x2563EB),
                violet: rgb(0x7C3AED),
                amber: rgb(0xB45309),
            }
        }
    }

    /// Fundo suave de um destaque (ícones, etiquetas, seleção).
    pub fn tint(&self, color: Color32) -> Color32 {
        self.tint_on(self.card, color)
    }

    pub fn tint_on(&self, base: Color32, color: Color32) -> Color32 {
        base.lerp_to_gamma(color, if self.dark { 0.16 } else { 0.11 })
    }

    pub fn apply(&self, ctx: &egui::Context) {
        ctx.set_theme(if self.dark { egui::Theme::Dark } else { egui::Theme::Light });
        let t = *self;
        ctx.all_styles_mut(move |style| {
            style.spacing.item_spacing = egui::vec2(10.0, 10.0);
            style.spacing.button_padding = egui::vec2(12.0, 8.0);
            style.spacing.interact_size.y = 36.0;
            style.spacing.combo_height = 320.0;
            style.interaction.selectable_labels = false;
            for (name, size) in [(egui::TextStyle::Body, 14.0), (egui::TextStyle::Button, 14.0), (egui::TextStyle::Small, 12.0)] {
                style.text_styles.insert(name, FontId::new(size, FontFamily::Proportional));
            }
            let v = &mut style.visuals;
            v.override_text_color = None;
            v.panel_fill = t.bg;
            v.window_fill = t.card;
            v.window_stroke = Stroke::new(1.0, t.line);
            v.window_corner_radius = CornerRadius::same(12);
            v.menu_corner_radius = CornerRadius::same(10);
            v.extreme_bg_color = t.field;
            v.text_edit_bg_color = Some(t.field);
            v.selection.bg_fill = t.tint(t.primary).lerp_to_gamma(t.primary, 0.35);
            v.selection.stroke = Stroke::new(1.0, t.primary);
            let radius = CornerRadius::same(9);
            for (w, fill, stroke) in [
                (&mut v.widgets.noninteractive, t.card, t.line),
                (&mut v.widgets.inactive, t.field, t.line),
                (&mut v.widgets.hovered, t.hover, t.line),
                (&mut v.widgets.active, t.hover, t.primary),
                (&mut v.widgets.open, t.field, t.primary),
            ] {
                w.bg_fill = fill;
                w.weak_bg_fill = fill;
                w.bg_stroke = Stroke::new(1.0, stroke);
                w.fg_stroke = Stroke::new(1.0, t.text);
                w.corner_radius = radius;
                w.expansion = 0.0;
            }
        });
    }
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (name, bytes) in [
        ("inter", &include_bytes!("../assets/fonts/Inter-Regular.otf")[..]),
        ("inter-semibold", &include_bytes!("../assets/fonts/Inter-SemiBold.otf")[..]),
        ("inter-bold", &include_bytes!("../assets/fonts/Inter-Bold.otf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    for (family, name) in [
        (FontFamily::Proportional, "inter"),
        (FontFamily::Name("semibold".into()), "inter-semibold"),
        (FontFamily::Name("bold".into()), "inter-bold"),
    ] {
        let mut list = vec![name.to_string()];
        list.extend(fallback.iter().cloned());
        fonts.families.insert(family, list);
    }
    ctx.set_fonts(fonts);
}
