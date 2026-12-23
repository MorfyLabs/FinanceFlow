//! Vendas e compras: a mesma tela, com textos diferentes.

use crate::icons::Icon;
use crate::theme::{Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::{App, dialogs::Dialog, store_dialogs::OrderForm};
use egui::{CornerRadius, Sense, Ui, vec2};
use financeflow_core::format::{date, money, quantity};
use financeflow_core::store::{Order, OrderKind};

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme, kind: OrderKind) {
    let sale = kind == OrderKind::Sale;
    let (title, subtitle, new) = if sale {
        ("Vendas", "Cada venda baixa o estoque e entra no caixa", "Nova venda")
    } else {
        ("Compras", "Cada compra abastece o estoque e sai do caixa", "Nova compra")
    };
    widgets::header(ui, t, title, subtitle, |ui| {
        if widgets::button(ui, t, new, Some(Icon::Plus), Style::Primary).clicked() {
            app.dialog = Some(Dialog::Order(Box::new(OrderForm::new(kind, app.today))));
        }
        widgets::month_picker(ui, t, &mut app.month, financeflow_core::Month::of(app.today));
    });
    let list: Vec<Order> = app.data.orders.iter().filter(|o| o.kind == kind && o.month() == app.month).cloned().collect();
    let total: i64 = list.iter().map(|o| o.total).sum();
    let third = if sale {
        ("Lucro bruto", money(list.iter().map(|o| o.profit()).sum()))
    } else {
        ("Itens comprados", quantity(list.iter().flat_map(|o| &o.items).map(|i| i.qty).sum()))
    };
    let cards = [(if sale { "Vendido no mês" } else { "Comprado no mês" }, money(total)), (if sale { "Vendas" } else { "Compras" }, list.len().to_string()), third];
    ui.columns(3, |columns| {
        for (ui, (label, value)) in columns.iter_mut().zip(cards) {
            widgets::card(ui, t, |ui| {
                text(ui, semibold(13.0), t.muted, label);
                text(ui, bold(23.0), t.text, value);
            });
        }
    });
    widgets::card(ui, t, |ui| {
        if list.is_empty() {
            let hint = if sale { "Registre a primeira venda do mês." } else { "Registre a entrada de mercadoria." };
            let nothing = if sale { "Nenhuma venda neste mês" } else { "Nenhuma compra neste mês" };
            widgets::empty(ui, t, if sale { Icon::Cart } else { Icon::Truck }, nothing, hint);
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, order) in list.iter().enumerate() {
            if i > 0 {
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
            }
            row(app, ui, t, order);
        }
    });
}

fn row(app: &mut App, ui: &mut Ui, t: &Theme, order: &Order) {
    let sale = order.kind == OrderKind::Sale;
    let name = format!("{} #{}", if sale { "Venda" } else { "Compra" }, order.id);
    let parts: Vec<_> = app.data.transactions.iter().filter(|x| x.order == Some(order.id)).collect();
    let open: i64 = parts.iter().filter(|x| !x.paid).map(|x| x.amount).sum();
    ui.horizontal(|ui| {
        ui.set_height(66.0);
        ui.spacing_mut().item_spacing.x = 12.0;
        widgets::icon_tile(ui, t, if sale { Icon::Cart } else { Icon::Truck }, if sale { t.green } else { t.blue }, 36.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.add_space(13.0);
            ui.set_max_width((ui.available_width() - 210.0).max(120.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let party = if order.party.is_empty() { name.clone() } else { format!("{name}  ·  {}", order.party) };
                text(ui, semibold(14.5), t.text, party);
                if open > 0 {
                    let what = if sale { "A receber" } else { "A pagar" };
                    widgets::badge(ui, t, &format!("{what} {}", money(open)), t.amber);
                }
                if parts.len() > 1 {
                    widgets::badge(ui, t, &format!("{}x", parts.len()), t.blue);
                }
            });
            let items = order.items.iter().map(|i| format!("{} {} {}", quantity(i.qty), i.unit_name, i.name)).collect::<Vec<_>>().join(", ");
            let detail = format!("{}  ·  {}  ·  {items}", date(order.date), order.payment);
            ui.add(egui::Label::new(egui::RichText::new(detail).font(regular(12.5)).color(t.muted)).truncate());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let what = if sale { "Cancelar venda" } else { "Cancelar compra" };
            if widgets::icon_button(ui, t, Icon::Trash, what).clicked() {
                app.dialog = Some(Dialog::CancelOrder(order.id, name.clone()));
            }
            ui.add_space(8.0);
            text(ui, semibold(16.0), t.text, money(order.total));
        });
    });
}
