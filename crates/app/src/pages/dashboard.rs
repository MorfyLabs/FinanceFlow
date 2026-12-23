use crate::icons::Icon;
use crate::theme::{CHART, Theme, bold, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::{App, Page, dialogs};
use egui::{Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use financeflow_core::format::{day_month, money, quantity};
use financeflow_core::store::OrderKind;
use financeflow_core::rules::{BudgetStatus, Level, budget_status, distribution, summary};
use financeflow_core::{Kind, Period};

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    widgets::header(ui, t, "Dashboard", "Visão geral da loja", |ui| {
        if widgets::button(ui, t, "Nova venda", Some(Icon::Cart), Style::Primary).clicked() {
            app.dialog = Some(dialogs::Dialog::Order(Box::new(crate::store_dialogs::OrderForm::new(OrderKind::Sale, app.today))));
        }
        widgets::month_picker(ui, t, &mut app.month, financeflow_core::Month::of(app.today));
    });
    let s = summary(&app.data.transactions, app.month, app.settings.carry_over);
    let cards = [
        ("Entradas do mês", s.income, Icon::Up, t.green, t.green),
        ("Saídas do mês", s.expense, Icon::Down, t.red, t.red),
        ("Saldo em conta", s.balance, Icon::Wallet, t.blue, if s.balance < 0 { t.red } else { t.text }),
        ("Saldo em poupança", s.savings, Icon::Safe, t.violet, if s.savings < 0 { t.red } else { t.text }),
    ];
    let per_row = if ui.available_width() < 900.0 { 2 } else { 4 };
    for row in cards.chunks(per_row) {
        ui.columns(per_row, |columns| {
            for (ui, &(label, value, icon, accent, ink)) in columns.iter_mut().zip(row) {
                widgets::card(ui, t, |ui| {
                    ui.horizontal(|ui| {
                        widgets::icon_tile(ui, t, icon, accent, 34.0);
                        text(ui, semibold(13.0), t.muted, label);
                    });
                    ui.add_space(4.0);
                    let size = if value.abs() >= 100_000_000 { 20.0 } else { 25.0 };
                    text(ui, bold(size), ink, money(value));
                });
            }
        });
    }
    store_row(app, ui, t);
    ui.add_space(4.0);

    let slices = distribution(&app.data.transactions, app.month);
    let month = app.month;
    let budgets: Vec<BudgetStatus> = app
        .data
        .budgets
        .iter()
        .filter(|b| b.period == Period::Mensal && b.year == month.year() && b.index == month.month())
        .map(|b| budget_status(b, &app.data.transactions))
        .collect();

    ui.columns(2, |columns| {
        widgets::card(&mut columns[0], t, |ui| {
            text(ui, semibold(16.0), t.text, "Para onde foi o dinheiro");
            text(ui, regular(12.5), t.muted, "Saídas pagas e o que foi guardado no mês");
            if slices.is_empty() {
                widgets::empty(ui, t, Icon::Reports, "Nenhuma saída confirmada", "Marque as transações como pagas para ver o gráfico.");
            } else {
                donut(ui, t, &slices);
            }
        });
        widgets::card(&mut columns[1], t, |ui| {
            ui.horizontal(|ui| {
                text(ui, semibold(16.0), t.text, "Orçamentos do mês");
                let alerts = budgets.iter().filter(|b| b.level != Level::Ok).count();
                if alerts > 0 {
                    widgets::badge(ui, t, &format!("{alerts} alerta{}", if alerts > 1 { "s" } else { "" }), t.amber);
                }
            });
            if budgets.is_empty() {
                widgets::empty(ui, t, Icon::Budgets, "Nenhum orçamento neste mês", "Defina um limite de gastos por categoria.");
                ui.vertical_centered(|ui| {
                    if widgets::button(ui, t, "Criar orçamento", Some(Icon::Plus), Style::Secondary).clicked() {
                        app.page = Page::Budgets;
                    }
                });
            } else {
                let mut sorted = budgets.clone();
                sorted.sort_by(|a, b| b.ratio().total_cmp(&a.ratio()));
                for status in sorted.iter().take(5) {
                    crate::pages::budgets::line(ui, t, status);
                }
                if widgets::button(ui, t, "Ver todos", None, Style::Secondary).clicked() {
                    app.page = Page::Budgets;
                }
            }
        });
    });
    ui.add_space(4.0);

    // O que ainda falta confirmar no mês.
    let pending: Vec<_> = app.data.transactions.iter().filter(|x| !x.paid && (x.month == app.month || x.date < app.today)).rev().cloned().collect();
    if !pending.is_empty() {
        widgets::card(ui, t, |ui| {
            ui.horizontal(|ui| {
                text(ui, semibold(16.0), t.text, "Aguardando confirmação");
                widgets::badge(ui, t, &pending.len().to_string(), t.amber);
            });
            for tx in pending.iter().take(6) {
                ui.horizontal(|ui| {
                    ui.set_height(38.0);
                    let income = tx.kind == Kind::Entrada;
                    widgets::icon_tile(ui, t, if income { Icon::Up } else { Icon::Down }, if income { t.green } else { t.red }, 32.0);
                    text(ui, semibold(13.5), t.text, &tx.category);
                    text(ui, regular(12.5), t.muted, day_month(tx.date));
                    if !tx.note.is_empty() {
                        text(ui, regular(12.5), t.muted, &tx.note);
                    }
                    if tx.date < app.today {
                        widgets::badge(ui, t, "Atrasado", t.red);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, t, "Confirmar", Some(Icon::Check), Style::Secondary).clicked() {
                            let ctx = ui.ctx().clone();
                            let result = app.db.set_paid(tx.id, true);
                            app.done(&ctx, result);
                        }
                        text(ui, semibold(14.0), if income { t.green } else { t.red }, money(tx.amount));
                    });
                });
            }
            if pending.len() > 6 && widgets::button(ui, t, "Ver todas", None, Style::Secondary).clicked() {
                app.page = Page::Transactions;
            }
        });
    }
}

/// Vendas, lucro, o que falta receber e pagar, e o estoque baixo.
fn store_row(app: &mut App, ui: &mut Ui, t: &Theme) {
    let sales: Vec<_> = app.data.orders.iter().filter(|o| o.kind == OrderKind::Sale && o.month() == app.month).collect();
    let revenue: i64 = sales.iter().map(|o| o.total).sum();
    let profit: i64 = sales.iter().map(|o| o.profit()).sum();
    let open = |kind| app.data.transactions.iter().filter(move |x| !x.paid && !x.savings && x.kind == kind);
    let receivable: i64 = open(Kind::Entrada).map(|x| x.amount).sum();
    let payable: i64 = open(Kind::Saida).map(|x| x.amount).sum();
    let late = |kind| open(kind).filter(|x| x.date < app.today).map(|x| x.amount).sum::<i64>();
    let note = |value: i64| if value > 0 { format!("{} em atraso", money(value)) } else { "Nada em atraso".to_string() };
    let cards = [
        ("Vendas do mês", money(revenue), format!("{} venda{}", sales.len(), if sales.len() == 1 { "" } else { "s" })),
        ("Lucro bruto", money(profit), "Vendas menos o custo dos itens".to_string()),
        ("A receber", money(receivable), note(late(Kind::Entrada))),
        ("A pagar", money(payable), note(late(Kind::Saida))),
    ];
    let per_row = if ui.available_width() < 900.0 { 2 } else { 4 };
    for row in cards.chunks(per_row) {
        ui.columns(per_row, |columns| {
            for (ui, (label, value, note)) in columns.iter_mut().zip(row) {
                widgets::card(ui, t, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    text(ui, semibold(13.0), t.muted, *label);
                    text(ui, bold(21.0), t.text, value);
                    text(ui, regular(12.0), t.muted, note);
                });
            }
        });
    }
    let low: Vec<_> = app.data.products.iter().filter(|p| !p.archived && p.low()).collect();
    if low.is_empty() {
        return;
    }
    let mut go = false;
    widgets::card(ui, t, |ui| {
        ui.horizontal(|ui| {
            widgets::icon_tile(ui, t, Icon::Alert, t.amber, 32.0);
            text(ui, semibold(14.0), t.text, format!("Estoque baixo: {} produto{}", low.len(), if low.len() == 1 { "" } else { "s" }));
            let names = low.iter().take(3).map(|p| format!("{} ({})", p.name, quantity(p.stock))).collect::<Vec<_>>().join(", ");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                go = widgets::button(ui, t, "Ver estoque", None, Style::Secondary).clicked();
                ui.add(egui::Label::new(egui::RichText::new(names).font(regular(12.5)).color(t.muted)).truncate());
            });
        });
    });
    if go {
        app.page = Page::Stock;
    }
}

/// Rosca com legenda.
fn donut(ui: &mut Ui, t: &Theme, slices: &[(String, i64)]) {
    let total: i64 = slices.iter().map(|s| s.1).sum::<i64>().max(1);
    // Do sétimo em diante, tudo vira "Outras".
    let mut shown: Vec<(String, i64)> = slices.iter().take(6).cloned().collect();
    let rest: i64 = slices.iter().skip(6).map(|s| s.1).sum();
    if rest > 0 {
        shown.push(("OUTRAS".into(), rest));
    }
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(180.0, 190.0), Sense::hover());
        let center = rect.center();
        let mut start = -std::f32::consts::FRAC_PI_2;
        for (i, (_, value)) in shown.iter().enumerate() {
            let sweep = *value as f32 / total as f32 * std::f32::consts::TAU;
            let gap = if shown.len() > 1 { 0.022_f32.min(sweep * 0.4) } else { 0.0 };
            let steps = (sweep * 30.0).ceil().max(2.0) as usize;
            let points = (0..=steps)
                .map(|s| {
                    let a = start + gap / 2.0 + (sweep - gap) * s as f32 / steps as f32;
                    center + 74.0 * vec2(a.cos(), a.sin())
                })
                .collect();
            ui.painter().add(Shape::line(points, Stroke::new(22.0, CHART[i % CHART.len()])));
            start += sweep;
        }
        ui.painter().text(center - vec2(0.0, 9.0), egui::Align2::CENTER_CENTER, "Total", regular(12.0), t.muted);
        let size = if total >= 10_000_000 { 13.0 } else { 16.0 };
        ui.painter().text(center + vec2(0.0, 9.0), egui::Align2::CENTER_CENTER, money(total), bold(size), t.text);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for (i, (name, value)) in shown.iter().enumerate() {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
                ui.painter().circle_filled(pos2(row.left() + 5.0, row.center().y), 4.5, CHART[i % CHART.len()]);
                let percent = format!("{:.0}%", *value as f64 / total as f64 * 100.0);
                let amount = ui.painter().text(row.right_center(), egui::Align2::RIGHT_CENTER, percent, semibold(12.5), t.text);
                let clip = Rect::from_min_max(row.min, pos2(amount.left() - 8.0, row.max.y));
                ui.painter().with_clip_rect(clip).text(pos2(row.left() + 18.0, row.center().y), egui::Align2::LEFT_CENTER, name, regular(12.5), t.muted);
            }
        });
    });
}
