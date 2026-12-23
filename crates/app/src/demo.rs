//! Dados de exemplo de uma loja, só para o modo `--capturas`.

use chrono::NaiveDate;
use financeflow_core::db::{Db, Result};
use financeflow_core::store::{Line, NewOrder, NewProduct, OrderKind};
use financeflow_core::{Kind, Month, NewTransaction, Period};

pub fn today() -> NaiveDate {
    day(12, 23)
}

fn day(month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, month, day).unwrap_or_default()
}

pub fn database() -> Result<Db> {
    let mut db = Db::open_memory()?;
    let mut ids = Vec::new();
    for (name, code, price, cost, stock, min) in [
        ("Camiseta básica preta", "7890001", 4_990, 2_100, 80_000, 10_000),
        ("Calça jeans", "7890002", 13_990, 6_800, 34_000, 8_000),
        ("Boné aba curva", "7890003", 3_990, 1_500, 30_000, 6_000),
        ("Tênis casual", "7890004", 18_990, 9_900, 22_000, 5_000),
        ("Meia (par)", "7890005", 1_290, 450, 70_000, 20_000),
        ("Jaqueta corta-vento", "7890006", 21_990, 11_500, 9_000, 4_000),
    ] {
        let p = NewProduct { name: name.into(), code: code.into(), unit: "un".into(), price, cost, min_stock: min };
        ids.push((db.save_product(None, &p, stock, day(10, 1))?, price));
    }
    for (month, date, who, payment, items, times, paid) in [
        (10, 6, "", "Pix", &[(0, 4), (4, 6)][..], 1, true),
        (10, 19, "", "Crédito", &[(1, 3), (3, 2)], 1, true),
        (11, 7, "", "Dinheiro", &[(2, 5), (0, 6)], 1, true),
        (11, 21, "", "Crédito", &[(5, 2), (1, 4)], 3, true),
        (12, 3, "Ana", "Pix", &[(3, 3), (4, 10)], 1, true),
        (12, 9, "", "Débito", &[(0, 12), (2, 4)], 1, true),
        (12, 12, "Carlos", "Fiado", &[(1, 2)], 1, false),
        (12, 18, "", "Crédito", &[(5, 3), (3, 4), (1, 5)], 3, true),
        (12, 22, "Júlia", "Pix", &[(0, 3), (3, 1), (4, 4)], 1, true),
        (12, 23, "", "Dinheiro", &[(2, 18)], 1, true),
    ] {
        let lines = items.iter().map(|&(i, n)| Line { product_id: ids[i].0, qty: n * 1000, unit: ids[i].1 }).collect();
        let order = NewOrder { kind: OrderKind::Sale, date: day(month, date), party: who.into(), payment: payment.into(), note: String::new(), discount: 0, installments: times, paid, lines };
        db.create_order(&order)?;
    }
    for (date, who, lines, times, paid) in [
        (2, "Malharia Sul", vec![Line { product_id: ids[0].0, qty: 30_000, unit: 2_100 }, Line { product_id: ids[4].0, qty: 40_000, unit: 450 }], 1, true),
        (15, "Calçados Norte", vec![Line { product_id: ids[3].0, qty: 10_000, unit: 9_900 }], 2, false),
    ] {
        let order = NewOrder { kind: OrderKind::Purchase, date: day(12, date), party: who.into(), payment: "Boleto".into(), note: String::new(), discount: 0, installments: times, paid, lines };
        db.create_order(&order)?;
    }
    let add = |name: &str, kind| db.add_category(name, kind);
    let rent = add("Aluguel", Kind::Saida)?;
    let energy = add("Energia", Kind::Saida)?;
    let internet = add("Internet", Kind::Saida)?;
    let marketing = add("Divulgação", Kind::Saida)?;
    let gear = add("Equipamentos", Kind::Saida)?;
    let save = db.categories()?.iter().find(|c| c.savings && c.kind == Kind::Entrada).map_or(0, |c| c.id);
    let mut tx = |category_id, amount, month, d, note: &str, paid, installments| {
        let date = day(month, d);
        db.add_transaction(&NewTransaction { category_id, amount, date, month: Month::of(date), note: note.into(), paid, installments })
    };
    for month in [10, 11, 12] {
        tx(rent, 180_000, month, 8, "Ponto da loja", true, 1)?;
        tx(energy, 28_000, month, 12, "", true, 1)?;
        tx(marketing, 15_000, month, 15, "Anúncios", true, 1)?;
    }
    tx(internet, 11_990, 12, 20, "", true, 1)?;
    tx(internet, 6_500, 12, 28, "Telefone", false, 1)?;
    tx(save, 50_000, 12, 6, "Reserva", true, 1)?;
    tx(gear, 32_000, 11, 25, "Computador do caixa", true, 10)?;
    for (category, limit) in [(energy, 30_000), (marketing, 15_000), (rent, 200_000)] {
        db.save_budget(None, category, limit, Period::Mensal, 2026, 12)?;
    }
    Ok(db)
}
