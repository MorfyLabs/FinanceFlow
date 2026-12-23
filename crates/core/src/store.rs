//! A loja: produtos, estoque, vendas e compras. Cada venda ou compra grava de uma vez os itens, o estoque e o financeiro.

use crate::db::{Db, Error, Result, invalid, shift};
use crate::{Kind, Month};
use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};

/// Valor de uma linha: quantidade (milésimos) vezes o preço unitário (centavos), arredondado.
pub fn line_total(qty: i64, unit: i64) -> i64 {
    ((qty as i128 * unit as i128 + 500) / 1000).min(i64::MAX as i128) as i64
}

#[derive(Clone, PartialEq, Debug)]
pub struct Product {
    pub id: i64,
    pub name: String,
    /// Código ou código de barras (opcional).
    pub code: String,
    pub unit: String,
    pub price: i64,
    pub cost: i64,
    pub min_stock: i64,
    /// Soma dos movimentos, em milésimos.
    pub stock: i64,
    /// Removido do catálogo, mas mantido no histórico.
    pub archived: bool,
}

impl Product {
    pub fn low(&self) -> bool {
        self.stock <= self.min_stock
    }
}

#[derive(Clone, Debug, Default)]
pub struct NewProduct {
    pub name: String,
    pub code: String,
    pub unit: String,
    pub price: i64,
    pub cost: i64,
    pub min_stock: i64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Move {
    pub date: NaiveDate,
    pub qty: i64,
    pub reason: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderKind {
    Sale,
    Purchase,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Line {
    pub product_id: i64,
    pub qty: i64,
    /// Preço de venda ou custo de compra, por unidade.
    pub unit: i64,
}

#[derive(Clone, Debug)]
pub struct NewOrder {
    pub kind: OrderKind,
    pub date: NaiveDate,
    /// Cliente ou fornecedor (opcional).
    pub party: String,
    /// Forma de pagamento.
    pub payment: String,
    pub note: String,
    pub discount: i64,
    pub installments: u32,
    /// A primeira parcela (ou o total) já foi paga.
    pub paid: bool,
    pub lines: Vec<Line>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Item {
    pub product_id: i64,
    pub name: String,
    pub unit_name: String,
    pub qty: i64,
    pub unit: i64,
    /// Custo da unidade no momento da venda (o lucro antigo não muda quando o custo muda).
    pub cost: i64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    pub id: i64,
    pub kind: OrderKind,
    pub date: NaiveDate,
    pub party: String,
    pub payment: String,
    pub note: String,
    pub discount: i64,
    pub total: i64,
    pub items: Vec<Item>,
}

impl Order {
    pub fn month(&self) -> Month {
        Month::of(self.date)
    }
    /// Lucro bruto de uma venda: o total menos o custo do que saiu.
    pub fn profit(&self) -> i64 {
        self.total - self.items.iter().map(|i| line_total(i.qty, i.cost)).sum::<i64>()
    }
}

fn iso(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

fn parse(date: String) -> NaiveDate {
    NaiveDate::parse_from_str(&date, "%Y-%m-%d").unwrap_or_default()
}

fn stock_of(conn: &Connection, product_id: i64) -> Result<i64> {
    Ok(conn.query_row("SELECT COALESCE(SUM(qty), 0) FROM stock_moves WHERE product_id = ?1", [product_id], |r| r.get(0))?)
}

fn add_move(conn: &Connection, product_id: i64, date: NaiveDate, qty: i64, reason: &str, order: Option<i64>) -> Result<()> {
    conn.execute(
        "INSERT INTO stock_moves (product_id, date, qty, reason, order_id) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![product_id, iso(date), qty, reason, order],
    )?;
    Ok(())
}

const MAX_MONEY: i64 = 100_000_000_000_000;

impl Db {
    pub fn products(&self) -> Result<Vec<Product>> {
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.name, p.code, p.unit, p.price, p.cost, p.min_stock, COALESCE(SUM(m.qty), 0), p.archived
             FROM products p LEFT JOIN stock_moves m ON m.product_id = p.id GROUP BY p.id ORDER BY p.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Product {
                id: r.get(0)?,
                name: r.get(1)?,
                code: r.get(2)?,
                unit: r.get(3)?,
                price: r.get(4)?,
                cost: r.get(5)?,
                min_stock: r.get(6)?,
                stock: r.get(7)?,
                archived: r.get(8)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// `id`: `None` cadastra (com o estoque inicial), `Some` altera (o estoque só muda por movimento).
    pub fn save_product(&mut self, id: Option<i64>, p: &NewProduct, initial: i64, today: NaiveDate) -> Result<i64> {
        let (name, code) = (p.name.trim(), p.code.trim());
        if name.is_empty() {
            return invalid("Dê um nome para o produto.");
        }
        if p.price < 0 || p.cost < 0 || p.min_stock < 0 || initial < 0 || p.price > MAX_MONEY || p.cost > MAX_MONEY {
            return invalid("Valores e quantidades não podem ser negativos.");
        }
        let unit = if p.unit.trim().is_empty() { "un" } else { p.unit.trim() };
        let db = self.conn.transaction()?;
        if !code.is_empty() {
            let other: Option<i64> =
                db.query_row("SELECT id FROM products WHERE code = ?1 AND archived = 0", [code], |r| r.get(0)).optional()?;
            if other.is_some() && other != id {
                return invalid("Já existe um produto com esse código.");
            }
        }
        let id = match id {
            Some(id) => {
                db.execute(
                    "UPDATE products SET name = ?2, code = ?3, unit = ?4, price = ?5, cost = ?6, min_stock = ?7 WHERE id = ?1",
                    params![id, name, code, unit, p.price, p.cost, p.min_stock],
                )?;
                id
            }
            None => {
                db.execute(
                    "INSERT INTO products (name, code, unit, price, cost, min_stock) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![name, code, unit, p.price, p.cost, p.min_stock],
                )?;
                let id = db.last_insert_rowid();
                if initial > 0 {
                    add_move(&db, id, today, initial, "Estoque inicial", None)?;
                }
                id
            }
        };
        db.commit()?;
        Ok(id)
    }

    /// Sem histórico o produto é apagado; com histórico, só sai do catálogo.
    pub fn delete_product(&self, id: i64) -> Result<()> {
        let used: i64 = self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM stock_moves WHERE product_id = ?1) + (SELECT COUNT(*) FROM order_items WHERE product_id = ?1)",
            [id],
            |r| r.get(0),
        )?;
        if used == 0 {
            self.conn.execute("DELETE FROM products WHERE id = ?1", [id])?;
        } else {
            self.conn.execute("UPDATE products SET archived = 1 WHERE id = ?1", [id])?;
        }
        Ok(())
    }

    /// Ajuste de estoque (contagem, perda, devolução). `delta` em milésimos.
    pub fn adjust_stock(&mut self, id: i64, delta: i64, reason: &str, date: NaiveDate) -> Result<()> {
        if delta == 0 {
            return invalid("A quantidade não mudou.");
        }
        let db = self.conn.transaction()?;
        if stock_of(&db, id)?.saturating_add(delta) < 0 {
            return invalid("O ajuste deixaria o estoque negativo.");
        }
        let reason = if reason.trim().is_empty() { "Ajuste" } else { reason.trim() };
        add_move(&db, id, date, delta, reason, None)?;
        db.commit()?;
        Ok(())
    }

    /// Histórico do produto, do mais novo para o mais antigo.
    pub fn moves(&self, product_id: i64) -> Result<Vec<Move>> {
        let mut stmt = self.conn.prepare("SELECT date, qty, reason FROM stock_moves WHERE product_id = ?1 ORDER BY date DESC, id DESC")?;
        let rows = stmt.query_map([product_id], |r| Ok(Move { date: parse(r.get(0)?), qty: r.get(1)?, reason: r.get(2)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Grava a venda ou compra, o movimento de estoque e os lançamentos. Se algo falhar, nada é gravado.
    pub fn create_order(&mut self, order: &NewOrder) -> Result<i64> {
        let sale = order.kind == OrderKind::Sale;
        if order.lines.is_empty() {
            return invalid("Adicione pelo menos um produto.");
        }
        if !(1..=120).contains(&order.installments) {
            return invalid("O número de parcelas deve ficar entre 1 e 120.");
        }
        let mut subtotal: i64 = 0;
        for line in &order.lines {
            if line.qty <= 0 {
                return invalid("Informe a quantidade de cada item.");
            }
            if !(0..=MAX_MONEY).contains(&line.unit) {
                return invalid("Confira o preço dos itens.");
            }
            subtotal = subtotal.saturating_add(line_total(line.qty, line.unit));
        }
        if order.discount < 0 || order.discount >= subtotal || subtotal > MAX_MONEY {
            return invalid("O total precisa ser maior que zero (confira o desconto).");
        }
        let total = subtotal - order.discount;
        if total < order.installments as i64 {
            return invalid("O total é pequeno demais para tantas parcelas.");
        }
        let db = self.conn.transaction()?;
        db.execute(
            "INSERT INTO orders (kind, date, party, payment, note, discount, total) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![!sale as i64, iso(order.date), order.party.trim(), order.payment, order.note.trim(), order.discount, total],
        )?;
        let id = db.last_insert_rowid();
        let label = format!("{} #{id}", if sale { "Venda" } else { "Compra" });
        for line in &order.lines {
            let (cost, name): (i64, String) =
                db.query_row("SELECT cost, name FROM products WHERE id = ?1", [line.product_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            // O estoque é conferido linha a linha, já contando as linhas anteriores do mesmo produto.
            if sale && stock_of(&db, line.product_id)? < line.qty {
                return Err(Error::Invalid(format!("Estoque insuficiente de {name}.")));
            }
            db.execute(
                "INSERT INTO order_items (order_id, product_id, qty, price, cost) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, line.product_id, line.qty, line.unit, if sale { cost } else { line.unit }],
            )?;
            add_move(&db, line.product_id, order.date, if sale { -line.qty } else { line.qty }, &label, Some(id))?;
            if !sale {
                db.execute("UPDATE products SET cost = ?2 WHERE id = ?1", params![line.product_id, line.unit])?;
            }
        }
        let (kind, category) = if sale { (Kind::Entrada, "VENDAS") } else { (Kind::Saida, "COMPRAS DE ESTOQUE") };
        let category: i64 = db.query_row(
            "SELECT id FROM categories WHERE name = ?1 AND kind = ?2 AND system = 1",
            params![category, kind.code()],
            |r| r.get(0),
        )?;
        let group: i64 = db.query_row("SELECT COALESCE(MAX(group_id), 0) + 1 FROM transactions", [], |r| r.get(0))?;
        let n = order.installments as i64;
        let note = if order.party.trim().is_empty() { label } else { format!("{label} · {}", order.party.trim()) };
        for i in 0..order.installments {
            // Os centavos que sobram da divisão vão na primeira parcela.
            let amount = total / n + if i == 0 { total % n } else { 0 };
            let date = shift(order.date, i);
            db.execute(
                "INSERT INTO transactions (category_id, amount, date, month, note, paid, installment, installments, group_id, order_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![category, amount, iso(date), Month::of(date).0, note, order.paid && i == 0, i + 1, order.installments, group, id],
            )?;
        }
        db.commit()?;
        Ok(id)
    }

    /// Da mais nova para a mais antiga.
    pub fn orders(&self) -> Result<Vec<Order>> {
        let mut stmt =
            self.conn.prepare("SELECT id, kind, date, party, payment, note, discount, total FROM orders ORDER BY date DESC, id DESC")?;
        let rows = stmt.query_map([], |r| {
            Ok(Order {
                id: r.get(0)?,
                kind: if r.get::<_, i64>(1)? == 0 { OrderKind::Sale } else { OrderKind::Purchase },
                date: parse(r.get(2)?),
                party: r.get(3)?,
                payment: r.get(4)?,
                note: r.get(5)?,
                discount: r.get(6)?,
                total: r.get(7)?,
                items: Vec::new(),
            })
        })?;
        let mut orders: Vec<Order> = rows.collect::<rusqlite::Result<_>>()?;
        let index: std::collections::HashMap<i64, usize> = orders.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
        let mut stmt = self.conn.prepare(
            "SELECT i.order_id, i.product_id, p.name, p.unit, i.qty, i.price, i.cost
             FROM order_items i JOIN products p ON p.id = i.product_id ORDER BY i.id",
        )?;
        let items = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                Item { product_id: r.get(1)?, name: r.get(2)?, unit_name: r.get(3)?, qty: r.get(4)?, unit: r.get(5)?, cost: r.get(6)? },
            ))
        })?;
        for item in items {
            let (order, item) = item?;
            if let Some(&i) = index.get(&order) {
                orders[i].items.push(item);
            }
        }
        Ok(orders)
    }

    /// Desfaz a venda ou compra inteira: estoque e lançamentos.
    pub fn cancel_order(&mut self, id: i64) -> Result<()> {
        let db = self.conn.transaction()?;
        {
            let mut stmt = db.prepare(
                "SELECT p.name, SUM(m.qty),
                        (SELECT COALESCE(SUM(qty), 0) FROM stock_moves WHERE product_id = m.product_id)
                 FROM stock_moves m JOIN products p ON p.id = m.product_id WHERE m.order_id = ?1 GROUP BY m.product_id",
            )?;
            let mut rows = stmt.query([id])?;
            while let Some(r) = rows.next()? {
                if r.get::<_, i64>(2)? - r.get::<_, i64>(1)? < 0 {
                    return Err(Error::Invalid(format!(
                        "Parte de {} já foi vendida ou baixada. Ajuste o estoque antes de cancelar esta compra.",
                        r.get::<_, String>(0)?
                    )));
                }
            }
        }
        db.execute("DELETE FROM orders WHERE id = ?1", [id])?;
        db.commit()?;
        Ok(())
    }
}
