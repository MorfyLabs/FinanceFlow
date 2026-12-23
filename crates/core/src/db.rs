//! O banco local (um arquivo SQLite).

use crate::{Budget, Category, Kind, Month, NewTransaction, Period, Settings, Transaction};
use chrono::{Datelike, NaiveDate};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Error {
    /// Regra do app: a mensagem vai direto para a tela.
    Invalid(String),
    Db(rusqlite::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Invalid(text) => f.write_str(text),
            Error::Db(e) => write!(f, "Erro no banco de dados: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn invalid<T>(text: &str) -> Result<T> {
    Err(Error::Invalid(text.to_string()))
}

/// Pasta dos dados: `%LOCALAPPDATA%\MorfyLabs\FinanceFlow` (atualizar ou desinstalar o programa não a apaga).
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MorfyLabs").join("FinanceFlow")
}

const SCHEMA_1: &str = "
CREATE TABLE categories (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  kind INTEGER NOT NULL,
  savings INTEGER NOT NULL DEFAULT 0,
  system INTEGER NOT NULL DEFAULT 0,
  UNIQUE (name, kind)
);
CREATE TABLE transactions (
  id INTEGER PRIMARY KEY,
  category_id INTEGER NOT NULL REFERENCES categories(id),
  amount INTEGER NOT NULL CHECK (amount > 0),
  date TEXT NOT NULL,
  month INTEGER NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  paid INTEGER NOT NULL DEFAULT 0,
  installment INTEGER NOT NULL DEFAULT 1,
  installments INTEGER NOT NULL DEFAULT 1,
  group_id INTEGER,
  order_id INTEGER REFERENCES orders(id) ON DELETE CASCADE
);
CREATE TABLE products (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  code TEXT NOT NULL DEFAULT '',
  unit TEXT NOT NULL,
  price INTEGER NOT NULL CHECK (price >= 0),
  cost INTEGER NOT NULL CHECK (cost >= 0),
  min_stock INTEGER NOT NULL CHECK (min_stock >= 0),
  archived INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX products_code ON products(code) WHERE code <> '' AND archived = 0;
CREATE TABLE orders (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind INTEGER NOT NULL,
  date TEXT NOT NULL,
  party TEXT NOT NULL DEFAULT '',
  payment TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT '',
  discount INTEGER NOT NULL DEFAULT 0 CHECK (discount >= 0),
  total INTEGER NOT NULL CHECK (total > 0)
);
CREATE TABLE order_items (
  id INTEGER PRIMARY KEY,
  order_id INTEGER NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
  product_id INTEGER NOT NULL REFERENCES products(id),
  qty INTEGER NOT NULL CHECK (qty > 0),
  price INTEGER NOT NULL CHECK (price >= 0),
  cost INTEGER NOT NULL CHECK (cost >= 0)
);
CREATE TABLE stock_moves (
  id INTEGER PRIMARY KEY,
  product_id INTEGER NOT NULL REFERENCES products(id),
  date TEXT NOT NULL,
  qty INTEGER NOT NULL,
  reason TEXT NOT NULL,
  order_id INTEGER REFERENCES orders(id) ON DELETE CASCADE
);
CREATE INDEX stock_moves_product ON stock_moves(product_id);
CREATE INDEX transactions_month ON transactions(month);
CREATE TABLE budgets (
  id INTEGER PRIMARY KEY,
  category_id INTEGER NOT NULL REFERENCES categories(id),
  amount INTEGER NOT NULL CHECK (amount > 0),
  period INTEGER NOT NULL,
  year INTEGER NOT NULL,
  idx INTEGER NOT NULL,
  UNIQUE (category_id, period, year, idx)
);
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
INSERT INTO categories (name, kind, savings, system) VALUES
  ('POUPANÇA (ENTRADA)', 0, 1, 1), ('POUPANÇA (SAÍDA)', 1, 1, 1), ('VENDAS', 0, 0, 1), ('COMPRAS DE ESTOQUE', 1, 0, 1);
";

pub struct Db {
    pub(crate) conn: Connection,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::Invalid(format!("Não foi possível criar a pasta dos dados: {e}")))?;
        }
        Self::setup(Connection::open(path)?)
    }

    pub fn open_memory() -> Result<Self> {
        Self::setup(Connection::open_in_memory()?)
    }

    fn setup(conn: Connection) -> Result<Self> {
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > 1 {
            return invalid("Os dados foram gravados por uma versão mais nova do FinanceFlow. Atualize o programa.");
        }
        if version < 1 {
            conn.execute_batch(&format!("BEGIN; {SCHEMA_1} PRAGMA user_version = 1; COMMIT;"))?;
        }
        Ok(Db { conn })
    }

    pub fn categories(&self) -> Result<Vec<Category>> {
        let mut stmt = self.conn.prepare("SELECT id, name, kind, savings, system FROM categories ORDER BY name")?;
        let rows = stmt.query_map([], |r| {
            Ok(Category { id: r.get(0)?, name: r.get(1)?, kind: Kind::from_code(r.get(2)?), savings: r.get(3)?, system: r.get(4)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Cria (em maiúsculas, como no app original) e devolve o id.
    pub fn add_category(&self, name: &str, kind: Kind) -> Result<i64> {
        let name = name.trim().to_uppercase();
        if name.is_empty() {
            return invalid("Dê um nome para a categoria.");
        }
        if name.chars().count() > 60 {
            return invalid("O nome pode ter até 60 letras.");
        }
        let exists: Option<i64> = self
            .conn
            .query_row("SELECT id FROM categories WHERE name = ?1 AND kind = ?2", params![name, kind.code()], |r| r.get(0))
            .optional()?;
        if exists.is_some() {
            return invalid("Essa categoria já existe.");
        }
        self.conn.execute("INSERT INTO categories (name, kind) VALUES (?1, ?2)", params![name, kind.code()])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_category(&self, id: i64) -> Result<()> {
        let system: bool = self.conn.query_row("SELECT system FROM categories WHERE id = ?1", [id], |r| r.get(0))?;
        if system {
            return invalid("Esta é uma categoria fixa do sistema e não pode ser removida.");
        }
        let used: i64 = self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM transactions WHERE category_id = ?1) + (SELECT COUNT(*) FROM budgets WHERE category_id = ?1)",
            [id],
            |r| r.get(0),
        )?;
        if used > 0 {
            return invalid("A categoria está em uso por transações ou orçamentos. Troque-os antes de removê-la.");
        }
        self.conn.execute("DELETE FROM categories WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Todas, das mais novas para as mais antigas.
    pub fn transactions(&self) -> Result<Vec<Transaction>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, c.kind, c.id, c.name, c.savings, t.amount, t.date, t.month, t.note, t.paid, t.installment, t.installments,
                    t.group_id, t.order_id
             FROM transactions t JOIN categories c ON c.id = t.category_id ORDER BY t.date DESC, t.id DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            let date: String = r.get(6)?;
            Ok(Transaction {
                id: r.get(0)?,
                kind: Kind::from_code(r.get(1)?),
                category_id: r.get(2)?,
                category: r.get(3)?,
                savings: r.get(4)?,
                amount: r.get(5)?,
                date: NaiveDate::parse_from_str(&date, "%Y-%m-%d").unwrap_or_default(),
                month: Month(r.get(7)?),
                note: r.get(8)?,
                paid: r.get(9)?,
                installment: r.get(10)?,
                installments: r.get(11)?,
                group: r.get(12)?,
                order: r.get(13)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn check(tx: &NewTransaction) -> Result<()> {
        if tx.amount <= 0 {
            return invalid("Informe um valor maior que zero.");
        }
        if tx.amount > 100_000_000_000_000 {
            return invalid("O valor é grande demais.");
        }
        if !(1..=120).contains(&tx.installments) {
            return invalid("O número de parcelas deve ficar entre 1 e 120.");
        }
        Ok(())
    }

    /// Cria a transação. Com parcelas, uma por mês; só a primeira herda o "pago".
    pub fn add_transaction(&mut self, tx: &NewTransaction) -> Result<()> {
        Self::check(tx)?;
        let db = self.conn.transaction()?;
        let group: Option<i64> = if tx.installments > 1 {
            Some(db.query_row("SELECT COALESCE(MAX(group_id), 0) + 1 FROM transactions", [], |r| r.get(0))?)
        } else {
            None
        };
        for i in 0..tx.installments {
            db.execute(
                "INSERT INTO transactions (category_id, amount, date, month, note, paid, installment, installments, group_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    tx.category_id,
                    tx.amount,
                    shift(tx.date, i).format("%Y-%m-%d").to_string(),
                    tx.month.add(i as i32).0,
                    tx.note.trim(),
                    tx.paid && i == 0,
                    i + 1,
                    tx.installments,
                    group
                ],
            )?;
        }
        db.commit()?;
        Ok(())
    }

    /// Altera só esta transação (as outras parcelas ficam como estão).
    pub fn update_transaction(&self, id: i64, tx: &NewTransaction) -> Result<()> {
        Self::check(tx)?;
        self.check_free(id)?;
        self.conn.execute(
            "UPDATE transactions SET category_id = ?2, amount = ?3, date = ?4, month = ?5, note = ?6, paid = ?7 WHERE id = ?1",
            params![id, tx.category_id, tx.amount, tx.date.format("%Y-%m-%d").to_string(), tx.month.0, tx.note.trim(), tx.paid],
        )?;
        Ok(())
    }

    /// Lançamentos de venda ou compra só mudam junto com ela, senão o estoque fica errado.
    fn check_free(&self, id: i64) -> Result<()> {
        let order: Option<Option<i64>> =
            self.conn.query_row("SELECT order_id FROM transactions WHERE id = ?1", [id], |r| r.get(0)).optional()?;
        if order.flatten().is_some() {
            return invalid("Este lançamento veio de uma venda ou compra. Cancele a venda ou compra para desfazê-lo.");
        }
        Ok(())
    }

    pub fn set_paid(&self, id: i64, paid: bool) -> Result<()> {
        self.conn.execute("UPDATE transactions SET paid = ?2 WHERE id = ?1", params![id, paid])?;
        Ok(())
    }

    /// `all`: apaga todas as parcelas da mesma compra.
    pub fn delete_transaction(&self, id: i64, all: bool) -> Result<()> {
        self.check_free(id)?;
        if all {
            self.conn.execute(
                "DELETE FROM transactions WHERE id = ?1 OR group_id = (SELECT group_id FROM transactions WHERE id = ?1)",
                [id],
            )?;
        } else {
            self.conn.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
        }
        Ok(())
    }

    pub fn budgets(&self) -> Result<Vec<Budget>> {
        let mut stmt = self.conn.prepare(
            "SELECT b.id, c.id, c.name, b.amount, b.period, b.year, b.idx
             FROM budgets b JOIN categories c ON c.id = b.category_id ORDER BY c.name",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Budget {
                id: r.get(0)?,
                category_id: r.get(1)?,
                category: r.get(2)?,
                limit: r.get(3)?,
                period: Period::from_code(r.get(4)?),
                year: r.get(5)?,
                index: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// `id`: `None` cria, `Some` altera. No anual o índice é sempre 0.
    pub fn save_budget(&self, id: Option<i64>, category_id: i64, limit: i64, period: Period, year: i32, index: u32) -> Result<()> {
        if limit <= 0 {
            return invalid("Informe um limite maior que zero.");
        }
        let index = if period == Period::Anual { 0 } else { index };
        let other: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM budgets WHERE category_id = ?1 AND period = ?2 AND year = ?3 AND idx = ?4",
                params![category_id, period.code(), year, index],
                |r| r.get(0),
            )
            .optional()?;
        if other.is_some() && other != id {
            return invalid("Já existe um orçamento dessa categoria para esse período.");
        }
        match id {
            None => self.conn.execute(
                "INSERT INTO budgets (category_id, amount, period, year, idx) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![category_id, limit, period.code(), year, index],
            )?,
            Some(id) => self.conn.execute(
                "UPDATE budgets SET category_id = ?2, amount = ?3, period = ?4, year = ?5, idx = ?6 WHERE id = ?1",
                params![id, category_id, limit, period.code(), year, index],
            )?,
        };
        Ok(())
    }

    pub fn delete_budget(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM budgets WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn settings(&self) -> Result<Settings> {
        let read = |key: &str, default: bool| -> Result<bool> {
            let value: Option<String> =
                self.conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()?;
            Ok(value.map_or(default, |v| v == "1"))
        };
        let default = Settings::default();
        Ok(Settings { carry_over: read("carry_over", default.carry_over)?, dark: read("dark", default.dark)? })
    }

    pub fn save_settings(&self, settings: Settings) -> Result<()> {
        for (key, value) in [("carry_over", settings.carry_over), ("dark", settings.dark)] {
            self.conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
                params![key, if value { "1" } else { "0" }],
            )?;
        }
        Ok(())
    }

    /// Copia o banco inteiro para um arquivo novo.
    pub fn backup(&self, to: &Path) -> Result<()> {
        if to.exists() {
            std::fs::remove_file(to).map_err(|e| Error::Invalid(format!("Não foi possível substituir o arquivo: {e}")))?;
        }
        self.conn.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
        Ok(())
    }
}

/// Mesma data `months` meses depois (o dia 31 vira o último dia do mês).
pub(crate) fn shift(date: NaiveDate, months: u32) -> NaiveDate {
    let month = Month::of(date).add(months as i32);
    (1..=date.day())
        .rev()
        .find_map(|day| NaiveDate::from_ymd_opt(month.year(), month.month(), day))
        .unwrap_or(date)
}
