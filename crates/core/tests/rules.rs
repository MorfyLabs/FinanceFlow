use chrono::NaiveDate;
use financeflow_core::db::Db;
use financeflow_core::format::{money, parse_date, parse_money};
use financeflow_core::rules::{Level, budget_status, distribution, report, summary};
use financeflow_core::{Kind, Month, NewTransaction, Period, Settings, export};

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn tx(category_id: i64, amount: i64, date: NaiveDate, paid: bool) -> NewTransaction {
    NewTransaction { category_id, amount, date, month: Month::of(date), note: String::new(), paid, installments: 1 }
}

/// (salário, mercado, guardar, resgatar)
fn setup() -> (Db, i64, i64, i64, i64) {
    let db = Db::open_memory().unwrap();
    let salary = db.add_category("salário", Kind::Entrada).unwrap();
    let market = db.add_category("Mercado", Kind::Saida).unwrap();
    let cats = db.categories().unwrap();
    let save = cats.iter().find(|c| c.savings && c.kind == Kind::Entrada).unwrap().id;
    let take = cats.iter().find(|c| c.savings && c.kind == Kind::Saida).unwrap().id;
    (db, salary, market, save, take)
}

#[test]
fn balances_follow_paid_month_and_savings() {
    let (mut db, salary, market, save, take) = setup();
    db.add_transaction(&tx(salary, 500_000, day(2026, 1, 5), true)).unwrap();
    db.add_transaction(&tx(salary, 300_000, day(2026, 2, 5), true)).unwrap();
    db.add_transaction(&tx(market, 40_000, day(2026, 2, 7), true)).unwrap();
    db.add_transaction(&tx(market, 99_000, day(2026, 2, 8), false)).unwrap(); // pendente não conta
    db.add_transaction(&tx(save, 100_000, day(2026, 2, 9), true)).unwrap();
    db.add_transaction(&tx(take, 25_000, day(2026, 2, 10), true)).unwrap();
    let all = db.transactions().unwrap();
    let feb = Month::new(2026, 2);
    let s = summary(&all, feb, false);
    assert_eq!((s.income, s.expense, s.balance, s.savings), (300_000, 40_000, 185_000, 75_000));
    assert_eq!(summary(&all, feb, true).balance, 685_000);
    assert_eq!(distribution(&all, feb), vec![("POUPANÇA".to_string(), 100_000), ("MERCADO".to_string(), 40_000)]);
}

#[test]
fn installments_go_month_by_month_across_the_year() {
    let (mut db, _, market, ..) = setup();
    let mut new = tx(market, 10_000, day(2026, 12, 31), true);
    new.installments = 3;
    db.add_transaction(&new).unwrap();
    let mut all = db.transactions().unwrap();
    all.sort_by_key(|t| t.installment);
    assert_eq!(all.iter().map(|t| t.month).collect::<Vec<_>>(), vec![Month::new(2026, 12), Month::new(2027, 1), Month::new(2027, 2)]);
    assert_eq!(all[2].date, day(2027, 2, 28));
    assert_eq!(all.iter().map(|t| t.paid).collect::<Vec<_>>(), vec![true, false, false]);
    db.delete_transaction(all[1].id, false).unwrap();
    assert_eq!(db.transactions().unwrap().len(), 2);
    db.delete_transaction(all[0].id, true).unwrap();
    assert!(db.transactions().unwrap().is_empty());
}

#[test]
fn budget_counts_pending_and_marks_levels() {
    let (mut db, _, market, ..) = setup();
    db.save_budget(None, market, 100_000, Period::Trimestral, 2026, 1).unwrap();
    assert!(db.save_budget(None, market, 1, Period::Trimestral, 2026, 1).is_err());
    let level = |db: &Db| budget_status(&db.budgets().unwrap()[0], &db.transactions().unwrap()).level;
    db.add_transaction(&tx(market, 79_999, day(2026, 3, 31), false)).unwrap();
    db.add_transaction(&tx(market, 500_000, day(2026, 4, 1), true)).unwrap(); // fora do trimestre
    assert_eq!(level(&db), Level::Ok);
    db.add_transaction(&tx(market, 1, day(2026, 1, 1), false)).unwrap();
    assert_eq!(level(&db), Level::Alert);
    db.add_transaction(&tx(market, 20_001, day(2026, 1, 2), false)).unwrap();
    assert_eq!(level(&db), Level::Over);
}

#[test]
fn category_rules() {
    let (mut db, salary, market, save, _) = setup();
    assert!(db.add_category("  MERCADO ", Kind::Saida).is_err());
    assert!(db.add_category("Mercado", Kind::Entrada).is_ok());
    assert!(db.delete_category(save).is_err());
    db.add_transaction(&tx(market, 1_000, day(2026, 1, 1), true)).unwrap();
    assert!(db.delete_category(market).is_err());
    assert!(db.delete_category(salary).is_ok());
    assert!(db.add_transaction(&tx(market, 0, day(2026, 1, 1), true)).is_err());
}

#[test]
fn data_survives_reopening_and_backup() {
    let dir = std::env::temp_dir().join(format!("ff-teste-{}", std::process::id()));
    let path = dir.join("financeflow.db");
    {
        let db = Db::open(&path).unwrap();
        db.add_category("Luz", Kind::Saida).unwrap();
        db.save_settings(Settings { carry_over: true, dark: false }).unwrap();
        db.backup(&dir.join("copia.db")).unwrap();
        db.backup(&dir.join("copia.db")).unwrap();
    }
    for file in [&path, &dir.join("copia.db")] {
        let db = Db::open(file).unwrap();
        assert_eq!(db.categories().unwrap().len(), 3);
        assert_eq!(db.settings().unwrap(), Settings { carry_over: true, dark: false });
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn money_and_dates() {
    assert_eq!(money(123_456_789), "R$ 1.234.567,89");
    assert_eq!(money(-5), "-R$ 0,05");
    for (text, cents) in [("1234,56", 123_456), ("1.234,5", 123_450), ("R$ 1.234", 123_400), ("12.5", 1_250), ("7", 700), (",5", 50)] {
        assert_eq!(parse_money(text), Some(cents), "{text}");
    }
    for bad in ["", "-1", "1,234", "a", "1,2,3"] {
        assert_eq!(parse_money(bad), None, "{bad}");
    }
    assert_eq!(parse_date("07/03/26"), Some(day(2026, 3, 7)));
    assert_eq!(parse_date("31/02/2026"), None);
}

#[test]
fn exports() {
    let (mut db, _, market, ..) = setup();
    for i in 0..80 {
        let mut new = tx(market, 1_050, day(2026, 5, 1), i % 2 == 0);
        new.note = "=HYPERLINK(\"x\"); (ação)".into();
        db.add_transaction(&new).unwrap();
    }
    let r = report(&db.transactions().unwrap(), &[Month::new(2026, 5)]);
    assert_eq!((r.income, r.expense), (0, 84_000));
    let csv = export::csv(&r.transactions);
    assert!(csv.starts_with('\u{feff}'));
    assert!(csv.contains(";10,50;") && csv.contains("\"'=HYPERLINK(\"\"x\"\"); (ação)\""));
    let pdf = export::pdf("Maio de 2026", &r);
    assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
    assert!(String::from_utf8_lossy(&pdf).contains("/Count 2"));
}
