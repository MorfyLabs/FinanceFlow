use chrono::NaiveDate;
use financeflow_core::db::Db;
use financeflow_core::format::{parse_quantity, quantity};
use financeflow_core::rules::{report, summary};
use financeflow_core::store::{Line, NewOrder, NewProduct, OrderKind};
use financeflow_core::{Month, NewTransaction};

fn day(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

fn product(db: &mut Db, name: &str, price: i64, cost: i64, stock: i64) -> i64 {
    let p = NewProduct { name: name.into(), price, cost, ..Default::default() };
    db.save_product(None, &p, stock, day(1, 1)).unwrap()
}

fn order(kind: OrderKind, lines: Vec<Line>) -> NewOrder {
    NewOrder { kind, date: day(3, 10), party: "Maria".into(), payment: "Pix".into(), note: String::new(), discount: 0, installments: 1, paid: true, lines }
}

fn stock(db: &Db, id: i64) -> i64 {
    db.products().unwrap().iter().find(|p| p.id == id).unwrap().stock
}

#[test]
fn sale_moves_stock_and_money() {
    let mut db = Db::open_memory().unwrap();
    let shirt = product(&mut db, "Camiseta", 5_000, 2_000, 10_000);
    db.create_order(&order(OrderKind::Sale, vec![Line { product_id: shirt, qty: 3_000, unit: 5_000 }])).unwrap();
    assert_eq!(stock(&db, shirt), 7_000);
    let all = db.transactions().unwrap();
    let month = Month::new(2026, 3);
    assert_eq!(summary(&all, month, false).income, 15_000);
    assert_eq!(report(&all, &[month]).income, 15_000);
    assert_eq!(db.orders().unwrap()[0].profit(), 9_000);
}

#[test]
fn a_bad_line_writes_nothing() {
    let mut db = Db::open_memory().unwrap();
    let a = product(&mut db, "A", 100, 50, 5_000);
    let line = Line { product_id: a, qty: 3_000, unit: 100 };
    assert!(db.create_order(&order(OrderKind::Sale, vec![line, line])).is_err());
    assert_eq!(stock(&db, a), 5_000);
    assert!(db.orders().unwrap().is_empty() && db.transactions().unwrap().is_empty());
}

#[test]
fn installments_keep_cents_and_cancel_restores_everything() {
    let mut db = Db::open_memory().unwrap();
    let a = product(&mut db, "A", 10_000, 4_000, 2_000);
    let mut sale = order(OrderKind::Sale, vec![Line { product_id: a, qty: 1_000, unit: 10_000 }]);
    sale.installments = 3;
    let id = db.create_order(&sale).unwrap();
    let all = db.transactions().unwrap();
    assert_eq!(all.iter().map(|t| t.amount).sum::<i64>(), 10_000);
    assert_eq!(all.iter().filter(|t| t.paid).count(), 1);
    let t = &all[0];
    let edit = NewTransaction { category_id: t.category_id, amount: 1, date: t.date, month: t.month, note: String::new(), paid: true, installments: 1 };
    assert!(db.update_transaction(t.id, &edit).is_err());
    assert!(db.delete_transaction(t.id, true).is_err());
    db.set_paid(t.id, true).unwrap();
    db.cancel_order(id).unwrap();
    assert_eq!(stock(&db, a), 2_000);
    assert!(db.orders().unwrap().is_empty() && db.transactions().unwrap().is_empty());
}

#[test]
fn purchase_updates_cost_without_changing_old_profit() {
    let mut db = Db::open_memory().unwrap();
    let a = product(&mut db, "Fita", 300, 100, 1_000);
    db.create_order(&order(OrderKind::Sale, vec![Line { product_id: a, qty: 1_000, unit: 300 }])).unwrap();
    let buy = db.create_order(&order(OrderKind::Purchase, vec![Line { product_id: a, qty: 2_500, unit: 200 }])).unwrap();
    assert_eq!(db.products().unwrap()[0].cost, 200);
    assert_eq!(db.orders().unwrap().iter().find(|o| o.kind == OrderKind::Sale).unwrap().profit(), 200);
    assert_eq!(summary(&db.transactions().unwrap(), Month::new(2026, 3), false).expense, 500);
    db.create_order(&order(OrderKind::Sale, vec![Line { product_id: a, qty: 2_000, unit: 300 }])).unwrap();
    assert!(db.cancel_order(buy).is_err(), "o que foi comprado já saiu");
}

#[test]
fn products_and_adjustments() {
    let mut db = Db::open_memory().unwrap();
    let mut p = NewProduct { name: "Cabo".into(), code: "789".into(), ..Default::default() };
    let a = db.save_product(None, &p, 0, day(1, 1)).unwrap();
    assert!(db.save_product(None, &p, 0, day(1, 1)).is_err(), "código repetido");
    assert!(db.adjust_stock(a, -1, "perda", day(1, 2)).is_err());
    db.adjust_stock(a, 4_000, "contagem", day(1, 2)).unwrap();
    assert_eq!(db.moves(a).unwrap()[0].qty, 4_000);
    db.delete_product(a).unwrap();
    assert!(db.products().unwrap()[0].archived);
    p.name = "Cabo novo".into();
    let b = db.save_product(None, &p, 0, day(1, 1)).unwrap();
    db.delete_product(b).unwrap();
    assert_eq!(db.products().unwrap().len(), 1);
    assert!(db.categories().unwrap().iter().any(|c| c.name == "VENDAS" && db.delete_category(c.id).is_err()));
}

#[test]
fn quantities() {
    for (text, milli) in [("3", 3_000), ("1,5", 1_500), ("0,250", 250), (".5", 500)] {
        assert_eq!(parse_quantity(text), Some(milli), "{text}");
    }
    for bad in ["", "-1", "1,2345", "a"] {
        assert_eq!(parse_quantity(bad), None, "{bad}");
    }
    assert_eq!(quantity(3_000), "3");
    assert_eq!(quantity(1_500), "1,5");
    assert_eq!(quantity(-1_234_005), "-1.234,005");
    assert_eq!(quantity(10_000), "10");
}
