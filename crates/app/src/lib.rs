//! A interface do FinanceFlow.

pub mod captures;
pub mod demo;
#[cfg(windows)]
pub mod desktop;
mod files;
mod dialogs;
mod icons;
mod pages;
mod snapshot;
mod soft;
mod theme;
mod widgets;

use chrono::NaiveDate;
use egui::{Color32, CornerRadius, CursorIcon, Rect, Sense, Stroke, Ui, pos2, vec2};
use financeflow_core::db::{Db, data_dir};
use financeflow_core::{Budget, Category, Month, Period, Settings, Transaction};
use icons::Icon;
use theme::{Theme, bold, regular, semibold};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Transactions,
    Reports,
    Categories,
    Budgets,
    Settings,
}

const PAGES: [(Page, Icon, &str); 6] = [
    (Page::Dashboard, Icon::Dashboard, "Dashboard"),
    (Page::Transactions, Icon::Transactions, "Transações"),
    (Page::Reports, Icon::Reports, "Relatórios"),
    (Page::Categories, Icon::Categories, "Categorias"),
    (Page::Budgets, Icon::Budgets, "Orçamentos"),
    (Page::Settings, Icon::Settings, "Configurações"),
];

#[derive(Default)]
struct Data {
    categories: Vec<Category>,
    transactions: Vec<Transaction>,
    budgets: Vec<Budget>,
}

struct Toast {
    text: String,
    error: bool,
    until: f64,
}

pub struct App {
    db: Db,
    data: Data,
    settings: Settings,
    today: NaiveDate,
    pub page: Page,
    /// O mês do Dashboard e das Transações.
    month: Month,
    transactions: pages::transactions::State,
    reports: pages::reports::State,
    categories: pages::categories::State,
    budgets: pages::budgets::State,
    dialog: Option<dialogs::Dialog>,
    toast: Option<Toast>,
    themed: bool,
}

impl App {
    pub fn new(ctx: &egui::Context, db: Db, today: NaiveDate) -> Self {
        theme::install_fonts(ctx);
        let month = Month::of(today);
        let mut app = App {
            db,
            data: Data::default(),
            settings: Settings::default(),
            today,
            page: Page::Dashboard,
            month,
            transactions: Default::default(),
            reports: pages::reports::State::new(month),
            categories: Default::default(),
            budgets: pages::budgets::State::new(Period::Mensal, month),
            dialog: None,
            toast: None,
            themed: false,
        };
        app.reload(ctx);
        app
    }

    fn reload(&mut self, ctx: &egui::Context) {
        let read = || -> financeflow_core::db::Result<(Data, Settings)> {
            Ok((
                Data { categories: self.db.categories()?, transactions: self.db.transactions()?, budgets: self.db.budgets()? },
                self.db.settings()?,
            ))
        };
        match read() {
            Ok((data, settings)) => (self.data, self.settings) = (data, settings),
            Err(e) => self.fail(ctx, e.to_string()),
        }
        self.themed = false;
    }

    fn notify(&mut self, ctx: &egui::Context, text: impl Into<String>, error: bool) {
        let until = ctx.input(|i| i.time) + if error { 7.0 } else { 4.0 };
        self.toast = Some(Toast { text: text.into(), error, until });
    }

    fn fail(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notify(ctx, text, true);
    }

    /// Recarrega depois de uma mudança no banco; mostra o erro se ela falhou.
    fn done(&mut self, ctx: &egui::Context, result: financeflow_core::db::Result<()>) -> bool {
        match result {
            Ok(()) => {
                self.reload(ctx);
                true
            }
            Err(e) => {
                self.fail(ctx, e.to_string());
                false
            }
        }
    }

    fn set_settings(&mut self, ctx: &egui::Context, settings: Settings) {
        let result = self.db.save_settings(settings);
        self.done(ctx, result);
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let t = Theme::new(self.settings.dark);
        if !self.themed {
            t.apply(&ctx);
            self.themed = true;
        }
        ui.painter().rect_filled(ui.max_rect(), CornerRadius::ZERO, t.bg);
        egui::Panel::left("nav")
            .exact_size(226.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(t.sidebar))
            .show(ui, |ui| self.sidebar(ui, &t));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(t.bg)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(self.page as u8).auto_shrink([false, false]).show(ui, |ui| {
                let full = ui.available_rect_before_wrap();
                let width = (full.width() - 56.0).min(1120.0);
                let column = Rect::from_min_size(pos2(full.center().x - width / 2.0, full.top() + 26.0), vec2(width, f32::INFINITY));
                ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
                    ui.set_width(width);
                    match self.page {
                        Page::Dashboard => pages::dashboard::show(self, ui, &t),
                        Page::Transactions => pages::transactions::show(self, ui, &t),
                        Page::Reports => pages::reports::show(self, ui, &t),
                        Page::Categories => pages::categories::show(self, ui, &t),
                        Page::Budgets => pages::budgets::show(self, ui, &t),
                        Page::Settings => pages::settings::show(self, ui, &t),
                    }
                    ui.add_space(30.0);
                });
            });
        });
        dialogs::show(self, &ctx, &t);
        self.show_toast(&ctx, &t);
    }

    fn sidebar(&mut self, ui: &mut Ui, t: &Theme) {
        let area = ui.max_rect();
        let p = ui.painter();
        p.line_segment([area.right_top(), area.right_bottom()], Stroke::new(1.0, t.line));
        let logo = Rect::from_min_size(area.min + vec2(18.0, 22.0), vec2(42.0, 42.0));
        icons::logo(p, logo);
        p.text(logo.right_top() + vec2(12.0, 3.0), egui::Align2::LEFT_TOP, "FinanceFlow", bold(17.0), t.text);
        p.text(logo.right_top() + vec2(12.0, 25.0), egui::Align2::LEFT_TOP, "Gestão financeira", regular(12.0), t.muted);
        let mut y = area.top() + 92.0;
        for (page, icon, label) in PAGES {
            let row = Rect::from_min_size(pos2(area.left() + 12.0, y), vec2(area.width() - 24.0, 42.0));
            y += 46.0;
            let response = ui.interact(row, ui.scope_id().with(label), Sense::click());
            let selected = self.page == page;
            if selected || response.hovered() {
                ui.painter().rect_filled(row, CornerRadius::same(10), if selected { t.tint_on(t.sidebar, t.primary) } else { t.hover });
            }
            let ink = if selected { t.green } else { t.muted };
            icons::paint(ui.painter(), Rect::from_center_size(pos2(row.left() + 22.0, row.center().y), vec2(18.0, 18.0)), icon, ink);
            let color: Color32 = if selected { t.text } else { t.muted };
            ui.painter().text(pos2(row.left() + 42.0, row.center().y), egui::Align2::LEFT_CENTER, label, semibold(14.0), color);
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.page = page;
            }
        }
        // Tema, embaixo.
        let row = Rect::from_min_size(pos2(area.left() + 12.0, area.bottom() - 56.0), vec2(area.width() - 24.0, 42.0));
        let response = ui.interact(row, ui.scope_id().with("tema"), Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(row, CornerRadius::same(10), t.hover);
        }
        let (icon, label) = if t.dark { (Icon::Sun, "Tema claro") } else { (Icon::Moon, "Tema escuro") };
        icons::paint(ui.painter(), Rect::from_center_size(pos2(row.left() + 22.0, row.center().y), vec2(18.0, 18.0)), icon, t.muted);
        ui.painter().text(pos2(row.left() + 42.0, row.center().y), egui::Align2::LEFT_CENTER, label, semibold(14.0), t.muted);
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            let ctx = ui.ctx().clone();
            self.set_settings(&ctx, Settings { dark: !t.dark, ..self.settings });
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context, t: &Theme) {
        let Some(toast) = &self.toast else { return };
        let left = toast.until - ctx.input(|i| i.time);
        if left <= 0.0 {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        let color = if toast.error { t.red } else { t.green };
        egui::Area::new(egui::Id::unique("toast")).order(egui::Order::Tooltip).anchor(egui::Align2::RIGHT_BOTTOM, vec2(-20.0, -20.0)).show(
            ctx,
            |ui| {
                egui::Frame::new()
                    .fill(t.card)
                    .stroke(Stroke::new(1.0, color))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_max_width(360.0);
                        ui.label(egui::RichText::new(&toast.text).font(semibold(13.5)).color(t.text));
                    });
            },
        );
    }

    /// Onde o banco fica.
    fn data_folder() -> std::path::PathBuf {
        data_dir()
    }
}
