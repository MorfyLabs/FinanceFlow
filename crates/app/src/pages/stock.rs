use crate::icons::Icon;
use crate::theme::{Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::{App, dialogs::Dialog, store_dialogs::{AdjustForm, ProductForm}};
use egui::{CornerRadius, Sense, Ui, vec2};
use financeflow_core::format::{money, quantity};
use financeflow_core::store::{Product, line_total};

#[derive(Default)]
pub struct State {
    search: String,
    only_low: bool,
}

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    widgets::header(ui, t, "Estoque", "Produtos, preços e quantidades", |ui| {
        if widgets::button(ui, t, "Novo produto", Some(Icon::Plus), Style::Primary).clicked() {
            app.dialog = Some(Dialog::Product(ProductForm::new(None)));
        }
    });
    let active: Vec<&Product> = app.data.products.iter().filter(|p| !p.archived).collect();
    let low = active.iter().filter(|p| p.low()).count();
    let value = |price: fn(&Product) -> i64| active.iter().map(|p| line_total(p.stock, price(p))).sum::<i64>();
    let cards = [
        ("Produtos", active.len().to_string(), t.text),
        ("Estoque a preço de custo", money(value(|p| p.cost)), t.text),
        ("Estoque a preço de venda", money(value(|p| p.price)), t.text),
        ("Estoque baixo", low.to_string(), if low > 0 { t.amber } else { t.text }),
    ];
    ui.columns(4, |columns| {
        for (ui, (label, value, color)) in columns.iter_mut().zip(cards) {
            widgets::card(ui, t, |ui| {
                text(ui, semibold(12.5), t.muted, label);
                text(ui, bold(20.0), color, value);
            });
        }
    });
    ui.horizontal(|ui| {
        widgets::segmented(ui, t, &mut app.stock.only_low, &[(false, "Todos"), (true, "Estoque baixo")]);
        ui.add(
            egui::TextEdit::singleline(&mut app.stock.search)
                .hint_text("Buscar por nome ou código")
                .desired_width(ui.available_width().min(360.0))
                .margin(egui::Margin::symmetric(12, 10)),
        );
    });
    let search = app.stock.search.trim().to_lowercase();
    let list: Vec<Product> = active
        .into_iter()
        .filter(|p| !app.stock.only_low || p.low())
        .filter(|p| search.is_empty() || p.name.to_lowercase().contains(&search) || p.code.to_lowercase().contains(&search))
        .cloned()
        .collect();
    widgets::card(ui, t, |ui| {
        if list.is_empty() {
            widgets::empty(ui, t, Icon::Box, "Nenhum produto", "Cadastre os produtos da loja para vender e controlar o estoque.");
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, product) in list.iter().enumerate() {
            if i > 0 {
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
            }
            row(app, ui, t, product);
        }
    });
}

fn row(app: &mut App, ui: &mut Ui, t: &Theme, p: &Product) {
    ui.horizontal(|ui| {
        ui.set_height(60.0);
        ui.spacing_mut().item_spacing.x = 4.0;
        let name_width = (ui.available_width() - 480.0).max(150.0);
        ui.allocate_ui_with_layout(vec2(name_width, 60.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(name_width);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(11.0);
            ui.add(egui::Label::new(egui::RichText::new(&p.name).font(semibold(14.0)).color(t.text)).truncate());
            let code = if p.code.is_empty() { "Sem código".to_string() } else { p.code.clone() };
            text(ui, regular(12.0), t.muted, code);
        });
        for (label, value) in [("Venda", p.price), ("Custo", p.cost)] {
            ui.allocate_ui_with_layout(vec2(100.0, 60.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(100.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add_space(11.0);
                text(ui, regular(11.5), t.muted, label);
                text(ui, semibold(13.0), t.text, money(value));
            });
        }
        ui.allocate_ui_with_layout(vec2(110.0, 60.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_width(110.0);
            let color = if p.stock == 0 { t.red } else if p.low() { t.amber } else { t.green };
            widgets::badge(ui, t, &format!("{} {}", quantity(p.stock), p.unit), color);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, t, Icon::Trash, "Remover").clicked() {
                app.dialog = Some(Dialog::DeleteProduct(p.id, p.name.clone()));
            }
            if widgets::icon_button(ui, t, Icon::Edit, "Editar").clicked() {
                app.dialog = Some(Dialog::Product(ProductForm::new(Some(p))));
            }
            if widgets::icon_button(ui, t, Icon::History, "Histórico").clicked() {
                match app.db.moves(p.id) {
                    Ok(moves) => app.dialog = Some(Dialog::History(p.name.clone(), moves)),
                    Err(e) => app.fail(ui.ctx(), e.to_string()),
                }
            }
            if widgets::icon_button(ui, t, Icon::Adjust, "Ajustar estoque").clicked() {
                app.dialog = Some(Dialog::Adjust(AdjustForm::new(p)));
            }
        });
    });
}
