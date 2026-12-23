//! O modo `--capturas pasta`: fotografa as telas com dados de exemplo.

use crate::{App, Page, demo, dialogs::Dialog, snapshot};
use financeflow_core::db::Db;
use financeflow_core::{Month, Period, Settings};
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
enum Open {
    Nothing,
    NewTransaction,
    EditTransaction,
    DeleteInstallment,
    Budget,
    Sale,
    Product,
}

struct Scene(&'static str, Page, bool, bool, Open, (f32, f32));

const NORMAL: (f32, f32) = (1280.0, 820.0);
const SMALL: (f32, f32) = (1000.0, 660.0);

const SCENES: &[Scene] = &[
    Scene("01-dashboard-escuro", Page::Dashboard, true, true, Open::Nothing, NORMAL),
    Scene("02-dashboard-claro", Page::Dashboard, false, true, Open::Nothing, NORMAL),
    Scene("03-dashboard-vazio", Page::Dashboard, true, false, Open::Nothing, NORMAL),
    Scene("04-transacoes", Page::Transactions, true, true, Open::Nothing, NORMAL),
    Scene("05-relatorios", Page::Reports, true, true, Open::Nothing, (1280.0, 1400.0)),
    Scene("06-categorias", Page::Categories, false, true, Open::Nothing, NORMAL),
    Scene("07-orcamentos", Page::Budgets, true, true, Open::Nothing, NORMAL),
    Scene("08-configuracoes", Page::Settings, true, true, Open::Nothing, NORMAL),
    Scene("09-nova-transacao", Page::Transactions, true, true, Open::NewTransaction, NORMAL),
    Scene("10-editar-transacao", Page::Transactions, false, true, Open::EditTransaction, NORMAL),
    Scene("11-excluir-parcela", Page::Transactions, true, true, Open::DeleteInstallment, NORMAL),
    Scene("12-novo-orcamento", Page::Budgets, true, true, Open::Budget, NORMAL),
    Scene("13-dashboard-pequeno", Page::Dashboard, true, true, Open::Nothing, SMALL),
    Scene("14-transacoes-pequeno", Page::Transactions, false, true, Open::Nothing, SMALL),
    Scene("15-vendas", Page::Sales, true, true, Open::Nothing, NORMAL),
    Scene("16-estoque", Page::Stock, true, true, Open::Nothing, NORMAL),
    Scene("17-compras", Page::Purchases, false, true, Open::Nothing, NORMAL),
    Scene("18-nova-venda", Page::Sales, true, true, Open::Sale, NORMAL),
    Scene("19-novo-produto", Page::Stock, false, true, Open::Product, NORMAL),
    Scene("20-venda-pequena", Page::Sales, true, true, Open::Sale, SMALL),
    Scene("21-estoque-pequeno", Page::Stock, false, true, Open::Nothing, SMALL),
    Scene("22-dashboard-largo", Page::Dashboard, true, true, Open::Nothing, (1920.0, 1040.0)),
];

/// Fotografa em `dir` as cenas cujo nome tem algum dos pedaços em `only` (vazio: todas).
pub fn run(dir: &Path, only: &[&str]) -> Result<usize, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut count = 0;
    for scene in SCENES.iter().filter(|s| only.is_empty() || only.iter().any(|part| s.0.contains(part))) {
        let &Scene(name, page, dark, filled, open, size) = scene;
        let db = if filled { demo::database() } else { Db::open_memory() }.map_err(|e| e.to_string())?;
        db.save_settings(Settings { dark, carry_over: false }).map_err(|e| e.to_string())?;
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, db, demo::today());
        ctx.all_styles_mut(|style| style.animation_time = 0.0);
        app.page = page;
        if name.contains("relatorios") {
            app.reports = crate::pages::reports::State::year(Month::of(demo::today()));
        }
        let month = Month::of(demo::today());
        let installment = app.data.transactions.iter().find(|t| t.month == month && t.installments > 1).cloned();
        app.dialog = match open {
            Open::Nothing => None,
            Open::NewTransaction => Some(Dialog::new_transaction(demo::today(), month)),
            Open::EditTransaction => app.data.transactions.iter().find(|t| t.month == month && !t.note.is_empty()).map(Dialog::edit_transaction),
            Open::DeleteInstallment => installment.map(Dialog::DeleteTransaction),
            Open::Product => Some(Dialog::Product(crate::store_dialogs::ProductForm::new(None))),
            Open::Sale => {
                let mut form = crate::store_dialogs::OrderForm::new(financeflow_core::store::OrderKind::Sale, demo::today());
                for product in app.data.products.iter().take(3) {
                    form.add(product);
                }
                Some(Dialog::Order(Box::new(form)))
            }
            Open::Budget => Some(Dialog::budget(None, Period::Mensal, month.year(), month.month())),
        };
        let image = snapshot::capture(&ctx, size, 1.5, 6, |ui| app.ui(ui));
        let [w, h] = [image.width(), image.height()];
        let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        let buffer = image::RgbaImage::from_raw(w as u32, h as u32, bytes).ok_or("imagem com tamanho errado")?;
        buffer.save(dir.join(format!("{name}.png"))).map_err(|e| e.to_string())?;
        count += 1;
    }
    Ok(count)
}
