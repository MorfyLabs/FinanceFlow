//! A janela no Windows.

use crate::App;
use financeflow_core::db::{Db, data_dir};

struct Desktop(App);

impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.set_today(chrono::Local::now().date_naive());
        // Sem mexer no programa, ele ainda redesenha de vez em quando para a data virar.
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(60));
        self.0.ui(ui);
    }
}

fn error(message: String) {
    rfd::MessageDialog::new().set_title("FinanceFlow").set_description(message).set_level(rfd::MessageLevel::Error).show();
}

pub fn run() {
    let db = match Db::open(&data_dir().join("financeflow.db")) {
        Ok(db) => db,
        Err(e) => return error(format!("Não foi possível abrir seus dados em {}.\n\n{e}", data_dir().display())),
    };
    let icon = image::load_from_memory(include_bytes!("../assets/icon.png")).ok().map(|i| {
        let i = i.to_rgba8();
        egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
    });
    let mut viewport =
        egui::ViewportBuilder::default().with_title("FinanceFlow").with_inner_size([1280.0, 820.0]).with_min_inner_size([1000.0, 660.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    let today = chrono::Local::now().date_naive();
    let result = eframe::run_native(
        "FinanceFlow",
        options,
        Box::new(move |cc| Ok(Box::new(Desktop(App::new(&cc.egui_ctx, db, today))))),
    );
    if let Err(e) = result {
        error(format!("Não foi possível abrir a janela: {e}"));
    }
}
