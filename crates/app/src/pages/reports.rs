use crate::icons::Icon;
use crate::theme::{CHART, Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::App;
use egui::{Align2, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};
use financeflow_core::format::money;
use financeflow_core::rules::{MonthRow, Report, budget_status, report};
use financeflow_core::{Month, Period, export};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Range {
    Month,
    Quarter,
    Year,
    Custom,
}

pub struct State {
    range: Range,
    month: Month,
    year: i32,
    quarter: u32,
    from: Month,
    to: Month,
}

impl State {
    pub fn new(now: Month) -> Self {
        State { range: Range::Month, month: now, year: now.year(), quarter: (now.month() - 1) / 3 + 1, from: now.add(-5), to: now }
    }

    /// O relatório anual (usado nas capturas).
    pub fn year(now: Month) -> Self {
        State { range: Range::Year, ..State::new(now) }
    }

    fn months(&self) -> Vec<Month> {
        match self.range {
            Range::Month => vec![self.month],
            Range::Quarter => Period::Trimestral.months(self.year, self.quarter),
            Range::Year => Period::Anual.months(self.year, 0),
            Range::Custom => {
                let (a, b) = (self.from.min(self.to), self.from.max(self.to));
                // No máximo dez anos.
                (a.0..=b.0.min(a.0 + 119)).map(Month).collect()
            }
        }
    }

    fn title(&self) -> String {
        match self.range {
            Range::Month => self.month.label(),
            Range::Quarter => Period::Trimestral.describe(self.year, self.quarter),
            Range::Year => self.year.to_string(),
            Range::Custom => format!("{} a {}", self.from.min(self.to).label(), self.from.max(self.to).label()),
        }
    }
}

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    let months = app.reports.months();
    let data = report(&app.data.transactions, &months);
    let title = app.reports.title();
    let now = Month::of(app.today);
    widgets::header(ui, t, "Relatórios", "Análise das suas finanças", |ui| {
        ui.add_enabled_ui(!data.transactions.is_empty(), |ui| {
            if widgets::button(ui, t, "Exportar PDF", Some(Icon::Download), Style::Secondary).clicked() {
                let ctx = ui.ctx().clone();
                app.export(&ctx, "relatorio.pdf", "PDF", "pdf", &export::pdf(&title, &data));
            }
            if widgets::button(ui, t, "Exportar CSV", Some(Icon::Download), Style::Secondary).clicked() {
                let ctx = ui.ctx().clone();
                app.export(&ctx, "transacoes.csv", "CSV", "csv", export::csv(&data.transactions).as_bytes());
            }
        });
    });
    ui.horizontal(|ui| {
        let state = &mut app.reports;
        let ranges = [(Range::Month, "Mensal"), (Range::Quarter, "Trimestral"), (Range::Year, "Anual"), (Range::Custom, "Personalizado")];
        widgets::segmented(ui, t, &mut state.range, &ranges);
        match state.range {
            Range::Month => widgets::month_picker(ui, t, &mut state.month, now),
            Range::Quarter => {
                widgets::segmented(ui, t, &mut state.quarter, &[(1, "1º tri"), (2, "2º tri"), (3, "3º tri"), (4, "4º tri")]);
                year_picker(ui, t, &mut state.year);
            }
            Range::Year => year_picker(ui, t, &mut state.year),
            Range::Custom => {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        text(ui, regular(13.0), t.muted, "De");
                        ui.push_id("de", |ui| widgets::month_picker(ui, t, &mut state.from, now));
                        text(ui, regular(13.0), t.muted, "até");
                        ui.push_id("ate", |ui| widgets::month_picker(ui, t, &mut state.to, now));
                    });
                });
            }
        }
    });
    if data.transactions.is_empty() {
        widgets::card(ui, t, |ui| {
            widgets::empty(ui, t, Icon::Reports, "Sem dados para o período", "Selecione outro período ou adicione transações.")
        });
        return;
    }
    let balance = data.income - data.expense;
    let totals = [("Entradas", data.income, t.green), ("Saídas", data.expense, t.red), ("Saldo do período", balance, if balance < 0 { t.red } else { t.blue })];
    ui.columns(3, |columns| {
        for (ui, (label, value, color)) in columns.iter_mut().zip(totals) {
            widgets::card(ui, t, |ui| {
                text(ui, semibold(13.0), t.muted, label);
                text(ui, bold(23.0), color, money(value));
            });
        }
    });
    let sales: Vec<_> = app.data.orders.iter().filter(|o| o.kind == financeflow_core::store::OrderKind::Sale && months.contains(&o.month())).collect();
    if !sales.is_empty() {
        let revenue: i64 = sales.iter().map(|o| o.total).sum();
        let profit: i64 = sales.iter().map(|o| o.profit()).sum();
        widgets::card(ui, t, |ui| {
            ui.horizontal(|ui| {
                text(ui, semibold(16.0), t.text, "Vendas da loja");
                widgets::badge(ui, t, &format!("{}", sales.len()), t.blue);
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 36.0;
                let average = revenue / sales.len() as i64;
                for (label, value) in [("Vendido", revenue), ("Custo dos itens", revenue - profit), ("Lucro bruto", profit), ("Ticket médio", average)] {
                    ui.vertical(|ui| {
                        text(ui, regular(12.5), t.muted, label);
                        text(ui, bold(18.0), t.text, money(value));
                    });
                }
            });
        });
    }
    text(ui, regular(12.0), t.muted, "O relatório inclui transações pagas e pendentes; a poupança fica de fora dos totais.");
    if data.rows.len() > 1 {
        widgets::card(ui, t, |ui| {
            ui.horizontal(|ui| {
                text(ui, semibold(16.0), t.text, "Entradas e saídas por mês");
                widgets::badge(ui, t, "Entradas", t.green);
                widgets::badge(ui, t, "Saídas", t.red);
            });
            bars(ui, t, &data.rows);
        });
    }
    if !data.categories.is_empty() {
        widgets::card(ui, t, |ui| {
            text(ui, semibold(16.0), t.text, "Maiores saídas por categoria");
            categories(ui, t, &data);
        });
    }
    budgets(app, ui, t);
    if data.rows.len() > 1 {
        widgets::card(ui, t, |ui| {
            text(ui, semibold(16.0), t.text, "Resumo por mês");
            table_row(ui, t, ["Mês".into(), "Entradas".into(), "Saídas".into(), "Saldo".into()], [t.muted; 4]);
            for row in &data.rows {
                let balance = row.income - row.expense;
                table_row(
                    ui,
                    t,
                    [row.month.label(), money(row.income), money(row.expense), money(balance)],
                    [t.text, t.green, t.red, if balance < 0 { t.red } else { t.text }],
                );
            }
        });
    }
}

fn year_picker(ui: &mut Ui, t: &Theme, year: &mut i32) {
    if widgets::icon_button(ui, t, Icon::Left, "Ano anterior").clicked() {
        *year -= 1;
    }
    text(ui, semibold(14.0), t.text, year.to_string());
    if widgets::icon_button(ui, t, Icon::Right, "Próximo ano").clicked() {
        *year += 1;
    }
}

fn short_money(cents: i64) -> String {
    let value = cents as f64 / 100.0;
    let text = if value >= 1_000_000.0 {
        format!("{:.1} mi", value / 1_000_000.0)
    } else if value >= 1000.0 {
        format!("{:.1} mil", value / 1000.0)
    } else {
        format!("{value:.0}")
    };
    format!("R$ {}", text.replace('.', ",").replace(",0 ", " "))
}

fn bars(ui: &mut Ui, t: &Theme, rows: &[MonthRow]) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 230.0), Sense::hover());
    let plot = Rect::from_min_max(rect.min + vec2(68.0, 8.0), rect.max - vec2(0.0, 24.0));
    let top = rows.iter().map(|r| r.income.max(r.expense)).max().unwrap_or(0).max(100);
    for i in 0..=4 {
        let y = plot.bottom() - plot.height() * i as f32 / 4.0;
        ui.painter().line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], Stroke::new(1.0, t.line));
        ui.painter().text(pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, short_money(top * i / 4), regular(11.0), t.muted);
    }
    let slot = plot.width() / rows.len() as f32;
    let width = (slot * 0.28).min(30.0);
    let every = (44.0 / slot).ceil().max(1.0) as usize;
    let pointer = response.hover_pos();
    for (i, row) in rows.iter().enumerate() {
        let x = plot.left() + slot * (i as f32 + 0.5);
        for (value, color, offset) in [(row.income, t.green, -width - 1.0), (row.expense, t.red, 1.0)] {
            let height = plot.height() * value as f32 / top as f32;
            if value > 0 {
                let bar = Rect::from_min_max(pos2(x + offset, plot.bottom() - height), pos2(x + offset + width, plot.bottom()));
                ui.painter().rect_filled(bar, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, color);
            }
        }
        if i % every == 0 {
            ui.painter().text(pos2(x, plot.bottom() + 14.0), Align2::CENTER_CENTER, row.month.short(), regular(11.0), t.muted);
        }
    }
    if let Some(p) = pointer.filter(|p| plot.contains(*p)) {
        let row = rows[(((p.x - plot.left()) / slot) as usize).min(rows.len() - 1)];
        response.on_hover_text(format!("{}\nEntradas: {}\nSaídas: {}", row.month.label(), money(row.income), money(row.expense)));
    }
}

fn categories(ui: &mut Ui, t: &Theme, data: &Report) {
    let top = data.categories.first().map_or(1, |c| c.1).max(1);
    for (i, (name, value)) in data.categories.iter().take(10).enumerate() {
        ui.horizontal(|ui| {
            let (label, _) = ui.allocate_exact_size(vec2(190.0, 18.0), Sense::hover());
            ui.painter().with_clip_rect(label).text(label.left_center(), Align2::LEFT_CENTER, name, regular(12.5), t.text);
            let (track, _) = ui.allocate_exact_size(vec2((ui.available_width() - 190.0).max(60.0), 10.0), Sense::hover());
            let mut fill = track;
            fill.set_width((track.width() * *value as f32 / top as f32).max(4.0));
            ui.painter().rect_filled(fill, CornerRadius::same(3), CHART[i % CHART.len()]);
            let percent = *value as f64 / data.expense.max(1) as f64 * 100.0;
            text(ui, semibold(12.5), t.text, money(*value));
            text(ui, regular(12.0), t.muted, format!("{percent:.0}%"));
        });
    }
}

fn budgets(app: &App, ui: &mut Ui, t: &Theme) {
    let state = &app.reports;
    let (period, year, index) = match state.range {
        Range::Month => (Period::Mensal, state.month.year(), state.month.month()),
        Range::Quarter => (Period::Trimestral, state.year, state.quarter),
        Range::Year => (Period::Anual, state.year, 0),
        Range::Custom => return,
    };
    let list: Vec<_> = app
        .data
        .budgets
        .iter()
        .filter(|b| b.period == period && b.year == year && b.index == index)
        .map(|b| budget_status(b, &app.data.transactions))
        .collect();
    if list.is_empty() {
        return;
    }
    widgets::card(ui, t, |ui| {
        text(ui, semibold(16.0), t.text, "Orçamentos do período");
        for status in &list {
            crate::pages::budgets::line(ui, t, status);
        }
    });
}

fn table_row(ui: &mut Ui, t: &Theme, cells: [String; 4], colors: [egui::Color32; 4]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let step = rect.width() / 4.0;
    for (i, (cell, color)) in cells.into_iter().zip(colors).enumerate() {
        let (x, align) = if i == 0 { (rect.left(), Align2::LEFT_CENTER) } else { (rect.left() + step * (i as f32 + 1.0), Align2::RIGHT_CENTER) };
        ui.painter().text(pos2(x, rect.center().y), align, cell, regular(13.0), color);
    }
    ui.painter().line_segment([rect.left_bottom() + vec2(0.0, 3.0), rect.right_bottom() + vec2(0.0, 3.0)], Stroke::new(1.0, t.line));
}
