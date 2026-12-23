use crate::icons::{self, Icon};
use crate::theme::{Theme, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::{App, dialogs};
use egui::{CornerRadius, CursorIcon, Sense, Stroke, Ui, vec2};
use financeflow_core::format::{day_month, money};
use financeflow_core::{Kind, Transaction};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum KindFilter {
    #[default]
    All,
    Income,
    Expense,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PaidFilter {
    #[default]
    All,
    Paid,
    Pending,
}

#[derive(Default)]
pub struct State {
    kind: KindFilter,
    paid: PaidFilter,
    search: String,
}

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    widgets::header(ui, t, "Lançamentos", "Tudo o que entra e sai do caixa", |ui| {
        if widgets::button(ui, t, "Novo lançamento", Some(Icon::Plus), Style::Primary).clicked() {
            app.dialog = Some(dialogs::Dialog::new_transaction(app.today, app.month));
        }
        widgets::month_picker(ui, t, &mut app.month, financeflow_core::Month::of(app.today));
    });
    ui.horizontal(|ui| {
        let state = &mut app.transactions;
        widgets::segmented(ui, t, &mut state.kind, &[(KindFilter::All, "Todas"), (KindFilter::Income, "Entradas"), (KindFilter::Expense, "Saídas")]);
        widgets::segmented(ui, t, &mut state.paid, &[(PaidFilter::All, "Todas"), (PaidFilter::Paid, "Pagas"), (PaidFilter::Pending, "Pendentes")]);
        ui.add(
            egui::TextEdit::singleline(&mut state.search)
                .hint_text("Buscar categoria ou observação")
                .desired_width(ui.available_width().min(320.0))
                .margin(egui::Margin::symmetric(12, 10)),
        );
    });
    let state = &app.transactions;
    let search = state.search.trim().to_lowercase();
    let list: Vec<Transaction> = app
        .data
        .transactions
        .iter()
        .filter(|x| x.month == app.month)
        .filter(|x| match state.kind {
            KindFilter::All => true,
            KindFilter::Income => x.kind == Kind::Entrada,
            KindFilter::Expense => x.kind == Kind::Saida,
        })
        .filter(|x| match state.paid {
            PaidFilter::All => true,
            PaidFilter::Paid => x.paid,
            PaidFilter::Pending => !x.paid,
        })
        .filter(|x| search.is_empty() || x.category.to_lowercase().contains(&search) || x.note.to_lowercase().contains(&search))
        .cloned()
        .collect();
    if list.is_empty() {
        widgets::card(ui, t, |ui| {
            widgets::empty(ui, t, Icon::Transactions, "Nenhum lançamento encontrado", "Troque o mês ou os filtros, ou adicione uma nova.")
        });
        return;
    }
    let total = |kind| list.iter().filter(|x| x.kind == kind).map(|x| x.amount).sum::<i64>();
    ui.horizontal(|ui| {
        text(ui, regular(13.0), t.muted, format!("{} lançamento{}", list.len(), if list.len() == 1 { "" } else { "s" }));
        text(ui, semibold(13.0), t.green, format!("+ {}", money(total(Kind::Entrada))));
        text(ui, semibold(13.0), t.red, format!("- {}", money(total(Kind::Saida))));
    });
    widgets::card(ui, t, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, tx) in list.iter().enumerate() {
            if i > 0 {
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
            }
            row(app, ui, t, tx);
        }
    });
}

fn row(app: &mut App, ui: &mut Ui, t: &Theme, tx: &Transaction) {
    let income = tx.kind == Kind::Entrada;
    ui.horizontal(|ui| {
        ui.set_height(62.0);
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
        if tx.paid {
            ui.painter().circle_filled(rect.center(), 12.0, t.primary);
            icons::paint(ui.painter(), rect.shrink(6.0), Icon::Check, egui::Color32::WHITE);
        } else {
            let color = if response.hovered() { t.green } else { t.muted };
            ui.painter().circle_stroke(rect.center(), 11.0, Stroke::new(1.6, color));
        }
        let tip = if tx.paid { "Paga. Clique para voltar a pendente" } else { "Pendente. Clique para confirmar" };
        if response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip).clicked() {
            let ctx = ui.ctx().clone();
            let result = app.db.set_paid(tx.id, !tx.paid);
            app.done(&ctx, result);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                text(ui, semibold(14.5), t.text, &tx.category);
                if tx.installments > 1 {
                    widgets::badge(ui, t, &format!("Parcela {}/{}", tx.installment, tx.installments), t.blue);
                }
                if !tx.paid {
                    widgets::badge(ui, t, "Pendente", t.amber);
                }
            });
            let detail = if tx.note.is_empty() { day_month(tx.date) } else { format!("{}  ·  {}", day_month(tx.date), tx.note) };
            ui.add(egui::Label::new(egui::RichText::new(detail).font(regular(12.5)).color(t.muted)).truncate());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if let Some(order) = tx.order {
                if widgets::icon_button(ui, t, Icon::Close, "Cancelar a venda ou compra").clicked() {
                    app.dialog = Some(dialogs::Dialog::CancelOrder(order, tx.note.clone()));
                }
                // O lugar do botão de editar, para os valores ficarem alinhados.
                ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            } else {
                if widgets::icon_button(ui, t, Icon::Trash, "Excluir").clicked() {
                    app.dialog = Some(dialogs::Dialog::DeleteTransaction(tx.clone()));
                }
                if widgets::icon_button(ui, t, Icon::Edit, "Editar").clicked() {
                    app.dialog = Some(dialogs::Dialog::edit_transaction(tx));
                }
            }
            ui.add_space(10.0);
            let sign = if income { "+" } else { "-" };
            text(ui, semibold(16.0), if income { t.green } else { t.red }, format!("{sign} {}", money(tx.amount)));
        });
    });
}
