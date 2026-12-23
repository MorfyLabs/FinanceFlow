//! Janelas da loja: venda, compra, produto, ajuste e histórico.

use crate::App;
use crate::dialogs::{After, field, label, title_bar};
use crate::icons::Icon;
use crate::theme::{Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use chrono::NaiveDate;
use egui::{Sense, Ui, vec2};
use financeflow_core::format::{date, money, number, parse_date, parse_money, parse_quantity, quantity};
use financeflow_core::store::{Line, Move, NewOrder, NewProduct, OrderKind, Product, line_total};

const PAYMENTS: [&str; 6] = ["Dinheiro", "Pix", "Débito", "Crédito", "Boleto", "Fiado"];

struct FormLine {
    product_id: i64,
    qty: String,
    unit: String,
}

pub struct OrderForm {
    kind: OrderKind,
    search: String,
    lines: Vec<FormLine>,
    party: String,
    date: String,
    payment: &'static str,
    discount: String,
    installments: u32,
    paid: bool,
    error: String,
    /// Põe o cursor na busca ao abrir (o leitor de código de barras já pode ser usado).
    focus: bool,
}

impl OrderForm {
    pub fn new(kind: OrderKind, today: NaiveDate) -> Self {
        OrderForm {
            kind,
            search: String::new(),
            lines: Vec::new(),
            party: String::new(),
            date: date(today),
            payment: "Pix",
            discount: String::new(),
            installments: 1,
            paid: true,
            error: String::new(),
            focus: true,
        }
    }

    /// Quantidade e preço de cada linha.
    #[cfg(test)]
    pub fn summary(&self) -> Vec<(String, String)> {
        self.lines.iter().map(|l| (l.qty.clone(), l.unit.clone())).collect()
    }

    /// Acrescenta o produto; se ele já está na lista, soma uma unidade.
    pub fn add(&mut self, p: &Product) {
        if let Some(line) = self.lines.iter_mut().find(|l| l.product_id == p.id) {
            line.qty = quantity(parse_quantity(&line.qty).unwrap_or(0) + 1000);
        } else {
            let unit = if self.kind == OrderKind::Sale { p.price } else { p.cost };
            self.lines.push(FormLine { product_id: p.id, qty: "1".into(), unit: number(unit) });
        }
        self.search.clear();
    }

    fn totals(&self) -> (i64, i64) {
        let subtotal: i64 = self
            .lines
            .iter()
            .map(|l| line_total(parse_quantity(&l.qty).unwrap_or(0), parse_money(&l.unit).unwrap_or(0)))
            .sum();
        (subtotal, subtotal - parse_money(&self.discount).unwrap_or(0))
    }

    fn check(&self) -> Result<NewOrder, &'static str> {
        let mut lines = Vec::new();
        for l in &self.lines {
            lines.push(Line {
                product_id: l.product_id,
                qty: parse_quantity(&l.qty).filter(|q| *q > 0).ok_or("Confira as quantidades.")?,
                unit: parse_money(&l.unit).ok_or("Confira os preços.")?,
            });
        }
        let discount = if self.discount.trim().is_empty() { 0 } else { parse_money(&self.discount).ok_or("Confira o desconto.")? };
        Ok(NewOrder {
            kind: self.kind,
            date: parse_date(&self.date).ok_or("Informe uma data válida (dd/mm/aaaa).")?,
            party: self.party.clone(),
            payment: self.payment.to_string(),
            note: String::new(),
            discount,
            installments: self.installments,
            paid: self.paid,
            lines,
        })
    }
}

pub(crate) fn order(app: &mut App, ui: &mut Ui, t: &Theme, form: &mut OrderForm) -> After {
    let sale = form.kind == OrderKind::Sale;
    ui.set_width(720.0);
    if title_bar(ui, t, if sale { "Nova venda" } else { "Nova compra" }) {
        return After::Close;
    }
    label(ui, t, "Produto (nome ou código; Enter adiciona, funciona com leitor de código de barras)");
    let search = ui.add(field(&mut form.search, "Buscar produto", ui.available_width()).id_salt("busca-produto"));
    if std::mem::take(&mut form.focus) {
        search.request_focus();
    }
    let enter = search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let needle = form.search.trim().to_lowercase();
    let active = app.data.products.iter().filter(|p| !p.archived);
    let found: Vec<&Product> = active
        .clone()
        .filter(|p| needle.is_empty() || p.name.to_lowercase().contains(&needle) || p.code.to_lowercase().contains(&needle))
        .collect();
    let mut chosen: Option<&Product> = None;
    if enter && !needle.is_empty() {
        // O código exato vale mais que um pedaço do nome.
        chosen = found.iter().find(|p| p.code.to_lowercase() == needle).or_else(|| found.first()).copied();
        search.request_focus();
    }
    if active.count() == 0 {
        text(ui, regular(13.0), t.muted, "Cadastre primeiro os produtos na tela Estoque.");
    } else if !needle.is_empty() || form.lines.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for p in found.iter().take(6) {
                let name = format!("{}  ·  {}  ·  {} {}", p.name, money(if sale { p.price } else { p.cost }), quantity(p.stock), p.unit);
                if widgets::button(ui, t, &name, None, Style::Secondary).clicked() {
                    chosen = Some(p);
                }
            }
        });
    }
    if let Some(p) = chosen {
        form.add(p);
        form.error.clear();
    }

    let mut remove = None;
    egui::ScrollArea::vertical().id_salt("itens").max_height(170.0).auto_shrink([false, true]).show(ui, |ui| {
        for (i, line) in form.lines.iter_mut().enumerate() {
            let Some(p) = app.data.products.iter().find(|p| p.id == line.product_id) else { continue };
            ui.push_id(line.product_id, |ui| {
                ui.horizontal(|ui| {
                    let (name, _) = ui.allocate_exact_size(vec2(260.0, 36.0), Sense::hover());
                    ui.painter().with_clip_rect(name).text(name.left_center(), egui::Align2::LEFT_CENTER, &p.name, semibold(13.5), t.text);
                    ui.add(field(&mut line.qty, "Qtd", 56.0));
                    text(ui, regular(12.5), t.muted, format!("{} ×", p.unit));
                    ui.add(field(&mut line.unit, "0,00", 80.0));
                    let value = line_total(parse_quantity(&line.qty).unwrap_or(0), parse_money(&line.unit).unwrap_or(0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(ui, t, Icon::Close, "Tirar da lista").clicked() {
                            remove = Some(i);
                        }
                        text(ui, semibold(14.0), t.text, money(value));
                    });
                });
            });
        }
    });
    if let Some(i) = remove {
        form.lines.remove(i);
    }

    ui.spacing_mut().item_spacing.x = 14.0;
    let third = (ui.available_width() - 28.0) / 3.0;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            label(ui, t, if sale { "Cliente (opcional)" } else { "Fornecedor (opcional)" });
            ui.add(field(&mut form.party, "Nome", third).char_limit(80));
        });
        ui.vertical(|ui| {
            label(ui, t, "Data");
            ui.add(field(&mut form.date, "dd/mm/aaaa", third));
        });
        ui.vertical(|ui| {
            label(ui, t, "Desconto (R$)");
            ui.add(field(&mut form.discount, "0,00", third - 4.0));
        });
    });
    label(ui, t, "Forma de pagamento");
    let options = PAYMENTS.map(|p| (p, p));
    if widgets::segmented(ui, t, &mut form.payment, &options) {
        form.paid = !matches!(form.payment, "Fiado" | "Boleto");
    }
    let (subtotal, total) = form.totals();
    ui.horizontal(|ui| {
        let describe = |n: u32| if n == 1 { "Sem parcelar".to_string() } else { format!("{n}x de {}", money(total.max(0) / n as i64)) };
        egui::ComboBox::from_id_salt("vezes").width(200.0).selected_text(describe(form.installments)).show_ui(ui, |ui| {
            for n in 1..=12 {
                ui.selectable_value(&mut form.installments, n, describe(n));
            }
        });
        widgets::toggle(ui, t, &mut form.paid, "Pago");
        let what = match (sale, form.installments > 1) {
            (true, false) => "Já recebi",
            (true, true) => "Já recebi a primeira",
            (false, false) => "Já paguei",
            (false, true) => "Já paguei a primeira",
        };
        text(ui, regular(13.5), t.text, what);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            text(ui, bold(24.0), t.green, money(total.max(0)));
            if total != subtotal {
                text(ui, regular(12.5), t.muted, format!("Subtotal {}  ·  Total", money(subtotal)));
            } else {
                text(ui, regular(12.5), t.muted, "Total");
            }
        });
    });
    if !form.error.is_empty() {
        text(ui, semibold(13.0), t.red, &form.error);
    }
    let mut after = After::Keep;
    let mut save = false;
    ui.horizontal(|ui| {
        let finish = if sale { "Finalizar venda" } else { "Salvar compra" };
        save = widgets::button(ui, t, finish, Some(Icon::Check), Style::Primary).clicked();
        if widgets::button(ui, t, "Cancelar", None, Style::Secondary).clicked() {
            after = After::Close;
        }
    });
    if save {
        match form.check() {
            Ok(new) => match app.db.create_order(&new) {
                Ok(_) => {
                    app.month = financeflow_core::Month::of(new.date);
                    app.reload(ui.ctx());
                    app.notify(ui.ctx(), if sale { "Venda registrada." } else { "Compra registrada." }, false);
                    after = After::Close;
                }
                Err(e) => form.error = e.to_string(),
            },
            Err(e) => form.error = e.to_string(),
        }
    }
    after
}

pub struct ProductForm {
    id: Option<i64>,
    name: String,
    code: String,
    unit: String,
    price: String,
    cost: String,
    min: String,
    initial: String,
    error: String,
}

impl ProductForm {
    pub fn new(p: Option<&Product>) -> Self {
        ProductForm {
            id: p.map(|p| p.id),
            name: p.map(|p| p.name.clone()).unwrap_or_default(),
            code: p.map(|p| p.code.clone()).unwrap_or_default(),
            unit: p.map_or_else(|| "un".into(), |p| p.unit.clone()),
            price: p.map(|p| number(p.price)).unwrap_or_default(),
            cost: p.map(|p| number(p.cost)).unwrap_or_default(),
            min: p.map(|p| quantity(p.min_stock)).unwrap_or_default(),
            initial: String::new(),
            error: String::new(),
        }
    }

    fn check(&self) -> Result<(NewProduct, i64), &'static str> {
        let money = |s: &str, error| if s.trim().is_empty() { Ok(0) } else { parse_money(s).ok_or(error) };
        let amount = |s: &str, error| if s.trim().is_empty() { Ok(0) } else { parse_quantity(s).ok_or(error) };
        let product = NewProduct {
            name: self.name.clone(),
            code: self.code.clone(),
            unit: self.unit.clone(),
            price: money(&self.price, "Confira o preço de venda.")?,
            cost: money(&self.cost, "Confira o custo.")?,
            min_stock: amount(&self.min, "Confira o estoque mínimo.")?,
        };
        Ok((product, amount(&self.initial, "Confira o estoque atual.")?))
    }
}

/// Dois ou três campos lado a lado.
fn row(ui: &mut Ui, t: &Theme, fields: &mut [(&str, &'static str, &mut String)]) {
    let n = fields.len() as f32;
    let width = (ui.available_width() - 14.0 * (n - 1.0)) / n;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        for (title, hint, value) in fields.iter_mut() {
            ui.vertical(|ui| {
                label(ui, t, title);
                ui.add(field(value, hint, width - 4.0));
            });
        }
    });
}

/// Botões Salvar e Cancelar. Devolve (salvar, cancelar).
fn buttons(ui: &mut Ui, t: &Theme, error: &str) -> (bool, bool) {
    if !error.is_empty() {
        text(ui, semibold(13.0), t.red, error);
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let save = widgets::button(ui, t, "Salvar", Some(Icon::Check), Style::Primary).clicked();
        let cancel = widgets::button(ui, t, "Cancelar", None, Style::Secondary).clicked();
        (save, cancel)
    })
    .inner
}

pub(crate) fn product(app: &mut App, ui: &mut Ui, t: &Theme, form: &mut ProductForm) -> After {
    ui.set_width(520.0);
    if title_bar(ui, t, if form.id.is_some() { "Editar produto" } else { "Novo produto" }) {
        return After::Close;
    }
    row(ui, t, &mut [("Nome", "Ex.: Camiseta preta M", &mut form.name)]);
    row(ui, t, &mut [("Código ou código de barras", "Opcional", &mut form.code), ("Unidade", "un, kg, m…", &mut form.unit)]);
    row(ui, t, &mut [("Preço de venda (R$)", "0,00", &mut form.price), ("Custo (R$)", "0,00", &mut form.cost)]);
    if form.id.is_none() {
        row(ui, t, &mut [("Estoque atual", "0", &mut form.initial), ("Avisar quando chegar em", "0", &mut form.min)]);
    } else {
        row(ui, t, &mut [("Avisar quando chegar em", "0", &mut form.min)]);
        text(ui, regular(12.5), t.muted, "A quantidade muda por venda, compra ou ajuste de estoque.");
    }
    let (save, cancel) = buttons(ui, t, &form.error);
    if save {
        let today = app.today;
        match form.check() {
            Ok((new, initial)) => match app.db.save_product(form.id, &new, initial, today) {
                Ok(_) => {
                    app.reload(ui.ctx());
                    return After::Close;
                }
                Err(e) => form.error = e.to_string(),
            },
            Err(e) => form.error = e.to_string(),
        }
    }
    if cancel { After::Close } else { After::Keep }
}

pub struct AdjustForm {
    id: i64,
    name: String,
    stock: i64,
    counted: String,
    reason: String,
    error: String,
}

impl AdjustForm {
    pub fn new(p: &Product) -> Self {
        AdjustForm { id: p.id, name: p.name.clone(), stock: p.stock, counted: quantity(p.stock), reason: String::new(), error: String::new() }
    }
}

pub(crate) fn adjust(app: &mut App, ui: &mut Ui, t: &Theme, form: &mut AdjustForm) -> After {
    ui.set_width(460.0);
    if title_bar(ui, t, "Ajustar estoque") {
        return After::Close;
    }
    text(ui, semibold(14.0), t.text, format!("{}  ·  no sistema: {}", form.name, quantity(form.stock)));
    row(ui, t, &mut [("Quantidade que existe de verdade", "0", &mut form.counted)]);
    row(ui, t, &mut [("Motivo", "Contagem, perda, devolução…", &mut form.reason)]);
    let (save, cancel) = buttons(ui, t, &form.error);
    if save {
        match parse_quantity(&form.counted) {
            Some(counted) => match app.db.adjust_stock(form.id, counted - form.stock, &form.reason, app.today) {
                Ok(()) => {
                    app.reload(ui.ctx());
                    return After::Close;
                }
                Err(e) => form.error = e.to_string(),
            },
            None => form.error = "Informe a quantidade, como 12 ou 1,5.".into(),
        }
    }
    if cancel { After::Close } else { After::Keep }
}

pub(crate) fn history(ui: &mut Ui, t: &Theme, name: &str, moves: &[Move]) -> After {
    ui.set_width(480.0);
    if title_bar(ui, t, "Histórico do estoque") {
        return After::Close;
    }
    text(ui, semibold(14.0), t.muted, name);
    if moves.is_empty() {
        text(ui, regular(13.0), t.muted, "Nenhum movimento ainda.");
    }
    egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
        for m in moves {
            ui.horizontal(|ui| {
                text(ui, regular(13.0), t.muted, date(m.date));
                text(ui, regular(13.5), t.text, &m.reason);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let sign = if m.qty > 0 { "+" } else { "" };
                    text(ui, semibold(14.0), if m.qty > 0 { t.green } else { t.red }, format!("{sign}{}", quantity(m.qty)));
                });
            });
        }
    });
    After::Keep
}
