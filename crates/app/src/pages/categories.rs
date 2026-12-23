use crate::icons::Icon;
use crate::theme::{Theme, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::{App, dialogs};
use egui::{Sense, Ui, vec2};
use financeflow_core::{Category, Kind};

pub struct State {
    name: String,
    kind: Kind,
}

impl Default for State {
    fn default() -> Self {
        State { name: String::new(), kind: Kind::Saida }
    }
}

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    widgets::header(ui, t, "Categorias", "Organize suas entradas e saídas", |_| {});
    widgets::card(ui, t, |ui| {
        text(ui, semibold(16.0), t.text, "Nova categoria");
        ui.horizontal(|ui| {
            let state = &mut app.categories;
            let edit = ui.add(
                egui::TextEdit::singleline(&mut state.name)
                    .hint_text("Nome da categoria")
                    .char_limit(60)
                    .desired_width((ui.available_width() - 360.0).max(160.0))
                    .margin(egui::Margin::symmetric(12, 10)),
            );
            widgets::segmented(ui, t, &mut state.kind, &[(Kind::Saida, "Saída"), (Kind::Entrada, "Entrada")]);
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let clicked = widgets::button(ui, t, "Adicionar", Some(Icon::Plus), Style::Primary).clicked();
            if (enter || clicked) && !state.name.trim().is_empty() {
                let ctx = ui.ctx().clone();
                let result = app.db.add_category(&app.categories.name, app.categories.kind).map(|_| ());
                if app.done(&ctx, result) {
                    app.categories.name.clear();
                }
            }
        });
    });
    ui.columns(2, |columns| {
        list(app, &mut columns[0], t, Kind::Entrada, "Categorias de entrada");
        list(app, &mut columns[1], t, Kind::Saida, "Categorias de saída");
    });
}

fn list(app: &mut App, ui: &mut Ui, t: &Theme, kind: Kind, title: &str) {
    let items: Vec<Category> = app.data.categories.iter().filter(|c| c.kind == kind).cloned().collect();
    let color = if kind == Kind::Entrada { t.green } else { t.red };
    widgets::card(ui, t, |ui| {
        ui.horizontal(|ui| {
            widgets::icon_tile(ui, t, if kind == Kind::Entrada { Icon::Up } else { Icon::Down }, color, 30.0);
            text(ui, semibold(16.0), t.text, title);
            widgets::badge(ui, t, &items.len().to_string(), color);
        });
        ui.spacing_mut().item_spacing.y = 2.0;
        for category in items {
            ui.horizontal(|ui| {
                ui.set_height(36.0);
                let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, color);
                text(ui, regular(14.0), t.text, &category.name);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if category.savings {
                        widgets::badge(ui, t, "Fixa", t.violet);
                    } else if widgets::icon_button(ui, t, Icon::Trash, "Remover").clicked() {
                        app.dialog = Some(dialogs::Dialog::DeleteCategory(category.id, category.name.clone()));
                    }
                });
            });
        }
    });
}
