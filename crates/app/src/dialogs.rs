//! As janelas por cima: nova e editar transação, orçamento e confirmações.

use crate::icons::Icon;
use crate::theme::{Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::App;
use crate::store_dialogs::{self, AdjustForm, OrderForm, ProductForm};
use chrono::NaiveDate;
use egui::{CornerRadius, Stroke, Ui};
use financeflow_core::format::{date, money, number, parse_date, parse_money};
use financeflow_core::{Budget, Kind, Month, NewTransaction, Period, Transaction};

pub struct TransactionForm {
    id: Option<i64>,
    kind: Kind,
    category: Option<i64>,
    /// `Some`: digitando uma categoria nova.
    new_category: Option<String>,
    amount: String,
    date: String,
    month: Month,
    /// A pessoa escolheu o mês de referência: a data não o muda mais.
    month_chosen: bool,
    note: String,
    paid: bool,
    installments: u32,
    error: String,
}

pub struct BudgetForm {
    id: Option<i64>,
    category: Option<i64>,
    limit: String,
    period: Period,
    month: Month,
    error: String,
}

pub enum Dialog {
    Transaction(Box<TransactionForm>),
    Budget(BudgetForm),
    DeleteTransaction(Transaction),
    DeleteCategory(i64, String),
    DeleteBudget(i64, String),
    Order(Box<OrderForm>),
    Product(ProductForm),
    Adjust(AdjustForm),
    History(String, Vec<financeflow_core::store::Move>),
    CancelOrder(i64, String),
    DeleteProduct(i64, String),
}

impl Dialog {
    pub fn new_transaction(today: NaiveDate, month: Month) -> Self {
        Dialog::Transaction(Box::new(TransactionForm {
            id: None,
            kind: Kind::Saida,
            category: None,
            new_category: None,
            amount: String::new(),
            date: date(today),
            month,
            month_chosen: false,
            note: String::new(),
            paid: false,
            installments: 1,
            error: String::new(),
        }))
    }

    pub fn edit_transaction(tx: &Transaction) -> Self {
        Dialog::Transaction(Box::new(TransactionForm {
            id: Some(tx.id),
            kind: tx.kind,
            category: Some(tx.category_id),
            new_category: None,
            amount: number(tx.amount),
            date: date(tx.date),
            month: tx.month,
            month_chosen: true,
            note: tx.note.clone(),
            paid: tx.paid,
            installments: 1,
            error: String::new(),
        }))
    }

    pub fn budget(budget: Option<&Budget>, period: Period, year: i32, index: u32) -> Self {
        let month = match period {
            Period::Mensal => Month::new(year, index),
            Period::Trimestral => Month::new(year, (index.max(1) - 1) * 3 + 1),
            Period::Anual => Month::new(year, 1),
        };
        Dialog::Budget(BudgetForm {
            id: budget.map(|b| b.id),
            category: budget.map(|b| b.category_id),
            limit: budget.map(|b| number(b.limit)).unwrap_or_default(),
            period,
            month,
            error: String::new(),
        })
    }
}

/// O que fazer com a janela depois do quadro.
#[derive(PartialEq)]
pub(crate) enum After {
    Keep,
    Close,
}

pub fn show(app: &mut App, ctx: &egui::Context, t: &Theme) {
    let Some(mut dialog) = app.dialog.take() else { return };
    let frame = egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.line))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(24));
    let modal = egui::Modal::new(egui::Id::unique("dialog"))
        .frame(frame)
        .backdrop_color(egui::Color32::from_black_alpha(if t.dark { 170 } else { 110 }))
        .show(ctx, |ui| match &mut dialog {
            Dialog::Transaction(form) => transaction(app, ui, t, form),
            Dialog::Budget(form) => budget(app, ui, t, form),
            Dialog::DeleteTransaction(tx) => delete_transaction(app, ui, t, tx),
            Dialog::DeleteCategory(id, name) => {
                let message = format!("A categoria {name} será removida.");
                if confirm(ui, t, "Remover categoria?", &message) {
                    let result = app.db.delete_category(*id);
                    app.done(ui.ctx(), result);
                    return After::Close;
                }
                cancelled(ui)
            }
            Dialog::Order(form) => store_dialogs::order(app, ui, t, form),
            Dialog::Product(form) => store_dialogs::product(app, ui, t, form),
            Dialog::Adjust(form) => store_dialogs::adjust(app, ui, t, form),
            Dialog::History(name, moves) => store_dialogs::history(ui, t, name, moves),
            Dialog::CancelOrder(id, name) => {
                let message = format!("{name}: os itens voltam ao estoque como antes e os lançamentos são apagados.");
                if confirm(ui, t, "Cancelar esta operação?", &message) {
                    let result = app.db.cancel_order(*id);
                    app.done(ui.ctx(), result);
                    return After::Close;
                }
                cancelled(ui)
            }
            Dialog::DeleteProduct(id, name) => {
                let message = format!("{name} sai do catálogo. Vendas e compras antigas continuam no histórico.");
                if confirm(ui, t, "Remover produto?", &message) {
                    let result = app.db.delete_product(*id);
                    app.done(ui.ctx(), result);
                    return After::Close;
                }
                cancelled(ui)
            }
            Dialog::DeleteBudget(id, name) => {
                let message = format!("O orçamento de {name} será removido. As transações continuam.");
                if confirm(ui, t, "Remover orçamento?", &message) {
                    let result = app.db.delete_budget(*id);
                    app.done(ui.ctx(), result);
                    return After::Close;
                }
                cancelled(ui)
            }
        });
    // Esc fecha; clicar fora só fecha as confirmações, para não perder um formulário preenchido.
    let form = matches!(dialog, Dialog::Transaction(_) | Dialog::Budget(_) | Dialog::Order(_) | Dialog::Product(_) | Dialog::Adjust(_));
    let dismissed = if form { ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !egui::Popup::is_any_open(ctx) } else { modal.should_close() };
    if modal.inner == After::Keep && !dismissed {
        app.dialog = Some(dialog);
    }
}

pub(crate) fn cancelled(ui: &Ui) -> After {
    if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("cancel"))).unwrap_or(false) { After::Close } else { After::Keep }
}

pub(crate) fn confirm(ui: &mut Ui, t: &Theme, title: &str, message: &str) -> bool {
    ui.set_width(380.0);
    text(ui, bold(18.0), t.text, title);
    text(ui, regular(13.5), t.muted, message);
    ui.add_space(8.0);
    let mut yes = false;
    ui.horizontal(|ui| {
        yes = widgets::button(ui, t, "Confirmar", Some(Icon::Check), Style::Danger).clicked();
        if widgets::button(ui, t, "Voltar", None, Style::Secondary).clicked() {
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("cancel"), true));
        }
    });
    yes
}

fn delete_transaction(app: &mut App, ui: &mut Ui, t: &Theme, tx: &Transaction) -> After {
    ui.set_width(420.0);
    text(ui, bold(18.0), t.text, "Excluir lançamento?");
    text(ui, regular(13.5), t.muted, format!("{}  ·  {}  ·  {}", tx.category, money(tx.amount), date(tx.date)));
    if tx.installments > 1 {
        text(ui, regular(13.5), t.muted, format!("É a parcela {} de {}.", tx.installment, tx.installments));
    }
    text(ui, regular(13.5), t.muted, "Essa ação não pode ser desfeita.");
    ui.add_space(8.0);
    let mut choice = None;
    let mut after = After::Keep;
    ui.horizontal(|ui| {
        let one = if tx.installments > 1 { "Só esta parcela" } else { "Excluir" };
        if widgets::button(ui, t, one, Some(Icon::Trash), Style::Danger).clicked() {
            choice = Some(false);
        }
        if tx.installments > 1 && widgets::button(ui, t, "Todas as parcelas", None, Style::Danger).clicked() {
            choice = Some(true);
        }
        if widgets::button(ui, t, "Cancelar", None, Style::Secondary).clicked() {
            after = After::Close;
        }
    });
    if let Some(all) = choice {
        let result = app.db.delete_transaction(tx.id, all);
        app.done(ui.ctx(), result);
        after = After::Close;
    }
    after
}

/// Título e o X.
pub(crate) fn title_bar(ui: &mut Ui, t: &Theme, title: &str) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        text(ui, bold(20.0), t.text, title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = widgets::icon_button(ui, t, Icon::Close, "Fechar").clicked();
        });
    });
    close
}

pub(crate) fn label(ui: &mut Ui, t: &Theme, value: &str) {
    text(ui, semibold(12.5), t.muted, value);
}

pub(crate) fn field<'a>(value: &'a mut String, hint: &'static str, width: f32) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(value).hint_text(hint).desired_width(width).margin(egui::Margin::symmetric(12, 10))
}

fn category_combo(ui: &mut Ui, app: &App, kind: Kind, selected: &mut Option<i64>, width: f32) {
    let name = app.data.categories.iter().find(|c| Some(c.id) == *selected && c.kind == kind).map(|c| c.name.clone());
    if name.is_none() {
        *selected = None;
    }
    egui::ComboBox::from_id_salt("categoria").width(width).selected_text(name.unwrap_or_else(|| "Selecione…".into())).show_ui(ui, |ui| {
        for category in app.data.categories.iter().filter(|c| c.kind == kind) {
            ui.selectable_value(selected, Some(category.id), &category.name);
        }
    });
}

fn transaction(app: &mut App, ui: &mut Ui, t: &Theme, form: &mut TransactionForm) -> After {
    ui.set_width(560.0);
    if title_bar(ui, t, if form.id.is_some() { "Editar lançamento" } else { "Novo lançamento" }) {
        return After::Close;
    }
    widgets::segmented(ui, t, &mut form.kind, &[(Kind::Saida, "Saída"), (Kind::Entrada, "Entrada")]);
    let half = (ui.available_width() - 14.0) / 2.0;
    ui.spacing_mut().item_spacing.x = 14.0;

    label(ui, t, "Categoria");
    let mut create = false;
    if let Some(name) = &mut form.new_category {
        let mut stop = false;
        ui.horizontal(|ui| {
            let edit = ui.add(field(name, "Nome da nova categoria", half).char_limit(60));
            create = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            create |= widgets::button(ui, t, "Criar", Some(Icon::Check), Style::Primary).clicked();
            stop = widgets::button(ui, t, "Cancelar", None, Style::Secondary).clicked();
        });
        if stop {
            form.new_category = None;
        }
    } else {
        ui.horizontal(|ui| {
            category_combo(ui, app, form.kind, &mut form.category, half);
            if widgets::button(ui, t, "Nova categoria", Some(Icon::Plus), Style::Secondary).clicked() {
                form.new_category = Some(String::new());
            }
        });
    }
    if create {
        match app.db.add_category(form.new_category.as_deref().unwrap_or_default(), form.kind) {
            Ok(id) => {
                form.category = Some(id);
                form.new_category = None;
                form.error.clear();
                app.reload(ui.ctx());
            }
            Err(e) => form.error = e.to_string(),
        }
    }

    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            label(ui, t, if form.installments > 1 { "Valor de cada parcela (R$)" } else { "Valor (R$)" });
            ui.add(field(&mut form.amount, "0,00", half));
        });
        ui.vertical(|ui| {
            label(ui, t, "Data (dd/mm/aaaa)");
            if ui.add(field(&mut form.date, "dd/mm/aaaa", half)).changed()
                && !form.month_chosen
                && let Some(d) = parse_date(&form.date)
            {
                form.month = Month::of(d);
            }
        });
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            label(ui, t, "Mês de referência");
            let before = form.month;
            widgets::month_picker(ui, t, &mut form.month, Month::of(app.today));
            form.month_chosen |= form.month != before;
        });
        if form.id.is_none() {
            ui.vertical(|ui| {
                label(ui, t, "Parcelas");
                let amount = parse_money(&form.amount).unwrap_or(0);
                let describe = |n: u32| match (n, amount) {
                    (1, _) => "À vista".to_string(),
                    (n, 0) => format!("{n}x"),
                    (n, value) => format!("{n}x  ·  total {}", money(value.saturating_mul(n as i64))),
                };
                egui::ComboBox::from_id_salt("parcelas").width(half).selected_text(describe(form.installments)).show_ui(ui, |ui| {
                    for n in (1..=12).chain([15, 18, 24, 36, 48]) {
                        ui.selectable_value(&mut form.installments, n, describe(n));
                    }
                });
            });
        }
    });
    label(ui, t, "Observação");
    ui.add(field(&mut form.note, "Opcional", ui.available_width()).char_limit(200));
    ui.horizontal(|ui| {
        widgets::toggle(ui, t, &mut form.paid, "Já foi paga");
        let what = if form.kind == Kind::Entrada { "Já recebi" } else { "Já paguei" };
        text(ui, regular(13.5), t.text, what);
        if form.installments > 1 && form.paid {
            text(ui, regular(12.5), t.muted, "(vale para a primeira parcela)");
        }
    });
    if !form.error.is_empty() {
        text(ui, semibold(13.0), t.red, &form.error);
    }
    ui.add_space(4.0);
    let mut after = After::Keep;
    let mut save = false;
    ui.horizontal(|ui| {
        save = widgets::button(ui, t, "Salvar", Some(Icon::Check), Style::Primary).clicked();
        if widgets::button(ui, t, "Cancelar", None, Style::Secondary).clicked() {
            after = After::Close;
        }
    });
    if save {
        match check_transaction(form) {
            Ok(new) => {
                let result = match form.id {
                    Some(id) => app.db.update_transaction(id, &new),
                    None => app.db.add_transaction(&new),
                };
                match result {
                    Ok(()) => {
                        app.month = new.month;
                        app.reload(ui.ctx());
                        after = After::Close;
                    }
                    Err(e) => form.error = e.to_string(),
                }
            }
            Err(e) => form.error = e.to_string(),
        }
    }
    after
}

fn check_transaction(form: &TransactionForm) -> Result<NewTransaction, &'static str> {
    Ok(NewTransaction {
        category_id: form.category.ok_or("Escolha uma categoria.")?,
        amount: parse_money(&form.amount).filter(|v| *v > 0).ok_or("Informe um valor, como 150,00.")?,
        date: parse_date(&form.date).ok_or("Informe uma data válida (dd/mm/aaaa).")?,
        month: form.month,
        note: form.note.clone(),
        paid: form.paid,
        installments: form.installments,
    })
}

fn budget(app: &mut App, ui: &mut Ui, t: &Theme, form: &mut BudgetForm) -> After {
    ui.set_width(460.0);
    if title_bar(ui, t, if form.id.is_some() { "Editar orçamento" } else { "Novo orçamento" }) {
        return After::Close;
    }
    label(ui, t, "Categoria de saída");
    let name = app.data.categories.iter().find(|c| Some(c.id) == form.category).map(|c| c.name.clone());
    egui::ComboBox::from_id_salt("orcamento").width(ui.available_width()).selected_text(name.unwrap_or_else(|| "Selecione…".into())).show_ui(
        ui,
        |ui| {
            for category in app.data.categories.iter().filter(|c| c.kind == Kind::Saida && !c.savings) {
                ui.selectable_value(&mut form.category, Some(category.id), &category.name);
            }
        },
    );
    if !app.data.categories.iter().any(|c| c.kind == Kind::Saida && !c.savings) {
        text(ui, regular(12.5), t.muted, "Crie primeiro uma categoria de saída, na tela Categorias.");
    }
    label(ui, t, "Limite (R$)");
    ui.add(field(&mut form.limit, "0,00", ui.available_width()));
    label(ui, t, "Período");
    widgets::segmented(ui, t, &mut form.period, &[(Period::Mensal, "Mensal"), (Period::Trimestral, "Trimestral"), (Period::Anual, "Anual")]);
    let (year, index) = (
        form.month.year(),
        match form.period {
            Period::Mensal => form.month.month(),
            Period::Trimestral => (form.month.month() - 1) / 3 + 1,
            Period::Anual => 0,
        },
    );
    if form.period == Period::Mensal {
        widgets::month_picker(ui, t, &mut form.month, Month::of(app.today));
    } else {
        let step = if form.period == Period::Anual { 12 } else { 3 };
        ui.horizontal(|ui| {
            if widgets::icon_button(ui, t, Icon::Left, "Anterior").clicked() {
                form.month = form.month.add(-step);
            }
            text(ui, semibold(14.0), t.text, form.period.describe(year, index));
            if widgets::icon_button(ui, t, Icon::Right, "Próximo").clicked() {
                form.month = form.month.add(step);
            }
        });
    }
    if !form.error.is_empty() {
        text(ui, semibold(13.0), t.red, &form.error);
    }
    ui.add_space(4.0);
    let mut after = After::Keep;
    let mut save = false;
    ui.horizontal(|ui| {
        save = widgets::button(ui, t, "Salvar", Some(Icon::Check), Style::Primary).clicked();
        if widgets::button(ui, t, "Cancelar", None, Style::Secondary).clicked() {
            after = After::Close;
        }
    });
    if save {
        match (form.category, parse_money(&form.limit)) {
            (None, _) => form.error = "Escolha uma categoria.".into(),
            (_, None) => form.error = "Informe o limite, como 800,00.".into(),
            (Some(category), Some(limit)) => match app.db.save_budget(form.id, category, limit, form.period, year, index) {
                Ok(()) => {
                    app.reload(ui.ctx());
                    after = After::Close;
                }
                Err(e) => form.error = e.to_string(),
            },
        }
    }
    after
}
