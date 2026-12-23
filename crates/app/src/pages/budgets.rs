use crate::icons::Icon;
use crate::theme::{Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::{App, dialogs};
use egui::Ui;
use financeflow_core::format::money;
use financeflow_core::rules::{BudgetStatus, Level, budget_status};
use financeflow_core::{Month, Period};

pub struct State {
    period: Period,
    /// O mês escolhido; o trimestre e o ano saem dele.
    month: Month,
}

impl State {
    pub fn new(period: Period, month: Month) -> Self {
        State { period, month }
    }

    fn year_index(&self) -> (i32, u32) {
        let index = match self.period {
            Period::Mensal => self.month.month(),
            Period::Trimestral => (self.month.month() - 1) / 3 + 1,
            Period::Anual => 0,
        };
        (self.month.year(), index)
    }
}

fn color(t: &Theme, level: Level) -> egui::Color32 {
    match level {
        Level::Ok => t.green,
        Level::Alert => t.amber,
        Level::Over => t.red,
    }
}

/// Nome, gasto de limite e a barra.
pub fn line(ui: &mut Ui, t: &Theme, status: &BudgetStatus) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            text(ui, semibold(13.0), t.text, &status.budget.category);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                text(ui, regular(12.5), t.muted, format!("{} de {}", money(status.spent), money(status.budget.limit)));
            });
        });
        widgets::progress(ui, t, status.ratio(), color(t, status.level));
    });
}

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    widgets::header(ui, t, "Orçamentos", "Limites de gastos por categoria", |ui| {
        if widgets::button(ui, t, "Novo orçamento", Some(Icon::Plus), Style::Primary).clicked() {
            let (year, index) = app.budgets.year_index();
            app.dialog = Some(dialogs::Dialog::budget(None, app.budgets.period, year, index));
        }
    });
    let now = Month::of(app.today);
    ui.horizontal(|ui| {
        let state = &mut app.budgets;
        let periods = [(Period::Mensal, "Mensal"), (Period::Trimestral, "Trimestral"), (Period::Anual, "Anual")];
        widgets::segmented(ui, t, &mut state.period, &periods);
        match state.period {
            Period::Mensal => widgets::month_picker(ui, t, &mut state.month, now),
            period => {
                let step = if period == Period::Anual { 12 } else { 3 };
                if widgets::icon_button(ui, t, Icon::Left, "Anterior").clicked() {
                    state.month = state.month.add(-step);
                }
                let (year, index) = state.year_index();
                text(ui, semibold(14.0), t.text, period.describe(year, index));
                if widgets::icon_button(ui, t, Icon::Right, "Próximo").clicked() {
                    state.month = state.month.add(step);
                }
            }
        }
    });
    let (year, index) = app.budgets.year_index();
    let period = app.budgets.period;
    let mut list: Vec<BudgetStatus> = app
        .data
        .budgets
        .iter()
        .filter(|b| b.period == period && b.year == year && b.index == index)
        .map(|b| budget_status(b, &app.data.transactions))
        .collect();
    if list.is_empty() {
        widgets::card(ui, t, |ui| {
            widgets::empty(ui, t, Icon::Budgets, "Nenhum orçamento neste período", "Crie um limite para acompanhar os gastos de uma categoria.")
        });
        return;
    }
    list.sort_by(|a, b| b.ratio().total_cmp(&a.ratio()));
    let count = |level| list.iter().filter(|s| s.level == level).count();
    let summary = [("Dentro do limite", count(Level::Ok), t.green), ("Perto do limite", count(Level::Alert), t.amber), ("Estourados", count(Level::Over), t.red)];
    ui.columns(3, |columns| {
        for (ui, (label, value, color)) in columns.iter_mut().zip(summary) {
            widgets::card(ui, t, |ui| {
                text(ui, semibold(13.0), t.muted, label);
                text(ui, bold(23.0), color, value.to_string());
            });
        }
    });
    text(ui, regular(12.0), t.muted, "Contam as saídas do período, pagas ou pendentes.");
    let per_row = if ui.available_width() < 700.0 { 1 } else { 2 };
    for row in list.chunks(per_row) {
        ui.columns(per_row, |columns| {
            for (ui, status) in columns.iter_mut().zip(row) {
                widgets::card(ui, t, |ui| {
                    ui.horizontal(|ui| {
                        text(ui, semibold(15.0), t.text, &status.budget.category);
                        if status.level == Level::Over {
                            widgets::badge(ui, t, "Estourado", t.red);
                        } else if status.level == Level::Alert {
                            widgets::badge(ui, t, "Atenção", t.amber);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if widgets::icon_button(ui, t, Icon::Trash, "Remover").clicked() {
                                app.dialog = Some(dialogs::Dialog::DeleteBudget(status.budget.id, status.budget.category.clone()));
                            }
                            if widgets::icon_button(ui, t, Icon::Edit, "Editar").clicked() {
                                let b = &status.budget;
                                app.dialog = Some(dialogs::Dialog::budget(Some(b), b.period, b.year, b.index));
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        text(ui, bold(21.0), color(t, status.level), money(status.spent));
                        text(ui, regular(13.0), t.muted, format!("de {}", money(status.budget.limit)));
                    });
                    widgets::progress(ui, t, status.ratio(), color(t, status.level));
                    let left = status.budget.limit - status.spent;
                    let note = if left >= 0 { format!("Restam {}", money(left)) } else { format!("Passou {}", money(-left)) };
                    text(ui, regular(12.5), t.muted, format!("{:.0}% usado  ·  {note}", status.ratio() * 100.0));
                });
            }
        });
    }
}
