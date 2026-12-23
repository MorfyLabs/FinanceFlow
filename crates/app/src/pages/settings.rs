use crate::icons::Icon;
use crate::theme::{Theme, regular, semibold};
use crate::widgets::{self, Style, text};
use crate::App;
use egui::Ui;
use financeflow_core::Settings;

pub fn show(app: &mut App, ui: &mut Ui, t: &Theme) {
    widgets::header(ui, t, "Configurações", "Comportamento do aplicativo e seus dados", |_| {});
    let ctx = ui.ctx().clone();
    widgets::card(ui, t, |ui| {
        text(ui, semibold(16.0), t.text, "Saldo");
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                text(ui, semibold(14.0), t.text, "Levar o saldo dos meses anteriores");
                text(ui, regular(12.5), t.muted, "Ligado: o saldo em conta soma o que sobrou (ou faltou) antes. Desligado: cada mês começa do zero.");
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut on = app.settings.carry_over;
                if widgets::toggle(ui, t, &mut on, "Levar o saldo").changed() {
                    app.set_settings(&ctx, Settings { carry_over: on, ..app.settings });
                }
            });
        });
    });
    widgets::card(ui, t, |ui| {
        text(ui, semibold(16.0), t.text, "Aparência");
        let mut dark = app.settings.dark;
        if widgets::segmented(ui, t, &mut dark, &[(true, "Escuro"), (false, "Claro")]) {
            app.set_settings(&ctx, Settings { dark, ..app.settings });
        }
    });
    widgets::card(ui, t, |ui| {
        text(ui, semibold(16.0), t.text, "Seus dados");
        text(ui, regular(13.0), t.muted, "Tudo fica só neste computador, num arquivo de banco de dados. Nada é enviado para a internet.");
        text(ui, regular(12.5), t.muted, App::data_folder().display().to_string());
        ui.horizontal(|ui| {
            if widgets::button(ui, t, "Salvar uma cópia (backup)", Some(Icon::Download), Style::Secondary).clicked() {
                app.backup(&ctx);
            }
            #[cfg(windows)]
            if widgets::button(ui, t, "Abrir a pasta", None, Style::Secondary).clicked() {
                let _ = std::process::Command::new("explorer").arg(App::data_folder()).spawn();
            }
        });
    });
    widgets::card(ui, t, |ui| {
        text(ui, semibold(16.0), t.text, "Sobre");
        text(ui, regular(13.0), t.muted, format!("FinanceFlow {}  ·  MorfyLabs", env!("CARGO_PKG_VERSION")));
    });
}
