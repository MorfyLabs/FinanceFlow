//! Dados de exemplo, só para o modo `--capturas`.

use chrono::NaiveDate;
use financeflow_core::db::{Db, Result};
use financeflow_core::{Kind, Month, NewTransaction, Period};

pub fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 23).unwrap_or_default()
}

pub fn database() -> Result<Db> {
    let mut db = Db::open_memory()?;
    let add = |name: &str, kind| db.add_category(name, kind);
    let salary = add("Salário", Kind::Entrada)?;
    let extra = add("Freelance", Kind::Entrada)?;
    let rent = add("Aluguel", Kind::Saida)?;
    let market = add("Mercado", Kind::Saida)?;
    let energy = add("Energia", Kind::Saida)?;
    let internet = add("Internet", Kind::Saida)?;
    let transport = add("Transporte", Kind::Saida)?;
    let fun = add("Lazer", Kind::Saida)?;
    let computer = add("Notebook", Kind::Saida)?;
    let save = db.categories()?.iter().find(|c| c.savings && c.kind == Kind::Entrada).map_or(0, |c| c.id);
    let mut tx = |category_id, amount, month: u32, day, note: &str, paid, installments| {
        let date = NaiveDate::from_ymd_opt(2026, month, day).unwrap_or_default();
        db.add_transaction(&NewTransaction { category_id, amount, date, month: Month::of(date), note: note.into(), paid, installments })
    };
    for (month, scale) in [(7, 90), (8, 104), (9, 97), (10, 112), (11, 101), (12, 100)] {
        tx(salary, 520_000, month, 5, "", true, 1)?;
        tx(rent, 150_000, month, 8, "Apartamento", true, 1)?;
        tx(market, 1_180 * scale, month, 10, "Compra do mês", true, 1)?;
        tx(energy, 210 * scale, month, 12, "", true, 1)?;
        tx(transport, 390 * scale, month, 15, "Combustível", true, 1)?;
        tx(fun, 260 * scale, month, 18, "", true, 1)?;
        tx(save, 60_000, month, 6, "Reserva", true, 1)?;
    }
    tx(extra, 145_000, 12, 14, "Site para cliente", true, 1)?;
    tx(internet, 11_990, 12, 20, "", true, 1)?;
    tx(internet, 6_500, 12, 28, "Celular", false, 1)?;
    tx(market, 21_345, 12, 22, "Ceia", false, 1)?;
    tx(computer, 32_000, 11, 25, "Loja", true, 10)?;
    for (category, limit) in [(market, 150_000), (fun, 30_000), (transport, 40_000), (energy, 18_000), (rent, 160_000)] {
        db.save_budget(None, category, limit, Period::Mensal, 2026, 12)?;
    }
    Ok(db)
}
