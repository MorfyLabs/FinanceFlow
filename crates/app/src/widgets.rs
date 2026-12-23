//! Botões, cartões, seletor de mês e os outros pedaços usados em várias telas.

use crate::icons::{self, Icon};
use crate::theme::{Theme, bold, regular, semibold};
use egui::{Align2, Color32, CornerRadius, CursorIcon, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use financeflow_core::Month;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Primary,
    Secondary,
    Danger,
}

pub fn button(ui: &mut Ui, t: &Theme, label: &str, icon: Option<Icon>, style: Style) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), semibold(13.5), Color32::PLACEHOLDER);
    let extra = if icon.is_some() { 24.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + extra + 32.0, 38.0), Sense::click());
    let over = response.hovered() || response.has_focus();
    let (fill, line, ink) = match style {
        Style::Primary => (if over { t.primary_hover } else { t.primary }, Color32::TRANSPARENT, Color32::WHITE),
        Style::Secondary => (if over { t.hover } else { t.card }, t.line, t.text),
        Style::Danger => (if over { t.tint(t.red).lerp_to_gamma(t.red, 0.12) } else { t.tint(t.red) }, Color32::TRANSPARENT, t.red),
    };
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(10), fill, Stroke::new(1.0, line), StrokeKind::Inside);
    let mut x = rect.left() + 16.0;
    if let Some(icon) = icon {
        icons::paint(p, Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)), icon, ink);
        x += 24.0;
    }
    p.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, ink);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Botão só com o ícone. `name` é o que aparece ao passar o mouse.
pub fn icon_button(ui: &mut Ui, t: &Theme, icon: Icon, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    let over = response.hovered() || response.has_focus();
    if over {
        ui.painter().rect_filled(rect, CornerRadius::same(9), t.hover);
    }
    icons::paint(ui.painter(), rect.shrink(8.5), icon, if over { t.text } else { t.muted });
    response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name)
}

pub fn card<R>(ui: &mut Ui, t: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.line))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn text(ui: &mut Ui, font: egui::FontId, color: Color32, value: impl Into<String>) -> Response {
    ui.label(egui::RichText::new(value.into()).font(font).color(color))
}

/// Título da página, subtítulo e, à direita, os botões.
pub fn header(ui: &mut Ui, t: &Theme, title: &str, subtitle: &str, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            text(ui, bold(26.0), t.text, title);
            text(ui, regular(14.0), t.muted, subtitle);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), actions);
    });
    ui.add_space(8.0);
}

/// Escolha entre poucas opções, todas à mostra.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, t: &Theme, value: &mut T, options: &[(T, &str)]) -> bool {
    let galleys: Vec<_> = options.iter().map(|(_, l)| ui.painter().layout_no_wrap(l.to_string(), semibold(13.0), Color32::PLACEHOLDER)).collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 26.0).collect();
    let (rect, _) = ui.allocate_exact_size(vec2(widths.iter().sum::<f32>() + 8.0, 38.0), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(10), t.card, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let mut x = rect.left() + 4.0;
    let mut changed = false;
    for ((option, label), (galley, width)) in options.iter().zip(galleys.into_iter().zip(widths)) {
        let cell = Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(width, rect.height() - 8.0));
        x += width;
        let response = ui.interact(cell, ui.scope_id().with(("segment", rect.left() as i32, rect.top() as i32, *label)), Sense::click());
        let selected = *value == *option;
        if selected {
            ui.painter().rect_filled(cell, CornerRadius::same(7), t.tint(t.primary).lerp_to_gamma(t.primary, 0.12));
        } else if response.hovered() {
            ui.painter().rect_filled(cell, CornerRadius::same(7), t.hover);
        }
        let ink = if selected { t.green } else { t.muted };
        ui.painter().galley(cell.center() - galley.size() / 2.0, galley, ink);
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() && !selected {
            *value = *option;
            changed = true;
        }
    }
    changed
}

/// "‹ Dezembro de 2026 ›". Clicar no nome volta para o mês de hoje.
pub fn month_picker(ui: &mut Ui, t: &Theme, month: &mut Month, today: Month) {
    let (rect, _) = ui.allocate_exact_size(vec2(256.0, 40.0), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(10), t.card, Stroke::new(1.0, t.line), StrokeKind::Inside);
    for (icon, step, name, x) in [(Icon::Left, -1, "Mês anterior", rect.left() + 20.0), (Icon::Right, 1, "Próximo mês", rect.right() - 20.0)] {
        let area = Rect::from_center_size(pos2(x, rect.center().y), vec2(32.0, 32.0));
        let response = ui.interact(area, ui.scope_id().with(("month", step, rect.top() as i32)), Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(area, CornerRadius::same(8), t.hover);
        }
        icons::paint(ui.painter(), area.shrink(8.0), icon, t.text);
        if response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name).clicked() {
            *month = month.add(step);
        }
    }
    let middle = Rect::from_center_size(rect.center(), vec2(176.0, 32.0));
    let response = ui.interact(middle, ui.scope_id().with(("month-today", rect.top() as i32)), Sense::click());
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, month.label(), semibold(14.0), t.text);
    if *month != today && response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Voltar para o mês atual").clicked() {
        *month = today;
    }
}

/// Etiqueta pequena colorida.
pub fn badge(ui: &mut Ui, t: &Theme, label: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(label.to_string(), semibold(11.0), color);
    let (rect, _) = ui.allocate_exact_size(galley.size() + vec2(14.0, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(6), t.tint(color));
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
}

/// Quadrado colorido com um ícone.
pub fn icon_tile(ui: &mut Ui, t: &Theme, icon: Icon, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(10), t.tint(color));
    icons::paint(ui.painter(), rect.shrink(size * 0.24), icon, color);
}

/// Aviso de tela ou cartão sem nada.
pub fn empty(ui: &mut Ui, t: &Theme, icon: Icon, title: &str, hint: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(28.0);
        icon_tile(ui, t, icon, t.muted, 56.0);
        ui.add_space(4.0);
        text(ui, semibold(16.0), t.text, title);
        text(ui, regular(13.5), t.muted, hint);
        ui.add_space(28.0);
    });
}

/// Barra de progresso fina.
pub fn progress(ui: &mut Ui, t: &Theme, ratio: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), t.field);
    if ratio > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * ratio.min(1.0)).max(8.0));
        ui.painter().rect_filled(fill, CornerRadius::same(4), color);
    }
}

/// Liga e desliga.
pub fn toggle(ui: &mut Ui, t: &Theme, on: &mut bool, name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(44.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    ui.painter().rect_filled(rect, CornerRadius::same(12), if *on { t.primary } else { t.line });
    let x = if *on { rect.right() - 12.0 } else { rect.left() + 12.0 };
    ui.painter().circle_filled(pos2(x, rect.center().y), 9.0, Color32::WHITE);
    response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name)
}
