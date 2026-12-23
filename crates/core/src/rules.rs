//! Contas do painel, dos orçamentos e dos relatórios. As regras são as do app original (Base44).

use crate::{Budget, Kind, Month, Transaction};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Summary {
    /// Entradas pagas do mês (sem poupança).
    pub income: i64,
    /// Saídas pagas do mês (sem poupança).
    pub expense: i64,
    /// Saldo em conta.
    pub balance: i64,
    /// Saldo guardado, de todos os meses.
    pub savings: i64,
}

/// Efeito de uma transação paga no saldo em conta: guardar na poupança tira da conta, resgatar devolve.
fn on_balance(tx: &Transaction) -> i64 {
    match (tx.kind, tx.savings) {
        (Kind::Entrada, false) | (Kind::Saida, true) => tx.amount,
        (Kind::Saida, false) | (Kind::Entrada, true) => -tx.amount,
    }
}

pub fn summary(all: &[Transaction], month: Month, carry_over: bool) -> Summary {
    let mut s = Summary::default();
    for tx in all.iter().filter(|t| t.paid) {
        if tx.savings {
            s.savings += if tx.kind == Kind::Entrada { tx.amount } else { -tx.amount };
        }
        if tx.month == month {
            match (tx.kind, tx.savings) {
                (Kind::Entrada, false) => s.income += tx.amount,
                (Kind::Saida, false) => s.expense += tx.amount,
                _ => {}
            }
            s.balance += on_balance(tx);
        } else if carry_over && tx.month < month {
            s.balance += on_balance(tx);
        }
    }
    s
}

/// Soma por categoria, da maior para a menor.
pub fn by_category<'a>(txs: impl Iterator<Item = &'a Transaction>) -> Vec<(String, i64)> {
    let mut totals = std::collections::BTreeMap::<&str, i64>::new();
    for tx in txs {
        *totals.entry(tx.category.as_str()).or_default() += tx.amount;
    }
    let mut list: Vec<(String, i64)> = totals.into_iter().map(|(name, value)| (name.to_string(), value)).collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    list
}

/// O gráfico do painel: saídas pagas do mês por categoria, mais o que foi guardado.
pub fn distribution(all: &[Transaction], month: Month) -> Vec<(String, i64)> {
    let paid = || all.iter().filter(move |t| t.paid && t.month == month);
    let mut list = by_category(paid().filter(|t| t.kind == Kind::Saida && !t.savings));
    let saved: i64 = paid().filter(|t| t.savings && t.kind == Kind::Entrada).map(|t| t.amount).sum();
    if saved > 0 {
        list.push(("POUPANÇA".to_string(), saved));
        list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    }
    list
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Ok,
    /// De 80% a 100% do limite.
    Alert,
    /// Passou do limite.
    Over,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BudgetStatus {
    pub budget: Budget,
    /// Saídas do período na categoria, pagas ou não.
    pub spent: i64,
    pub level: Level,
}

impl BudgetStatus {
    pub fn ratio(&self) -> f32 {
        self.spent as f32 / self.budget.limit.max(1) as f32
    }
}

pub fn budget_status(budget: &Budget, all: &[Transaction]) -> BudgetStatus {
    let months = budget.period.months(budget.year, budget.index);
    let spent: i64 = all
        .iter()
        .filter(|t| t.kind == Kind::Saida && !t.savings && t.category_id == budget.category_id && months.contains(&t.month))
        .map(|t| t.amount)
        .sum();
    let level = if spent > budget.limit {
        Level::Over
    } else if spent * 5 >= budget.limit * 4 {
        Level::Alert
    } else {
        Level::Ok
    };
    BudgetStatus { budget: budget.clone(), spent, level }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MonthRow {
    pub month: Month,
    pub income: i64,
    pub expense: i64,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Report {
    pub income: i64,
    pub expense: i64,
    pub rows: Vec<MonthRow>,
    /// Saídas por categoria (sem poupança).
    pub categories: Vec<(String, i64)>,
    /// Transações do período, pagas ou não, como no app original.
    pub transactions: Vec<Transaction>,
}

pub fn report(all: &[Transaction], months: &[Month]) -> Report {
    let transactions: Vec<Transaction> = all.iter().filter(|t| months.contains(&t.month)).cloned().collect();
    let rows: Vec<MonthRow> = months
        .iter()
        .map(|&month| {
            let sum = |kind| transactions.iter().filter(|t| t.month == month && t.kind == kind && !t.savings).map(|t| t.amount).sum();
            MonthRow { month, income: sum(Kind::Entrada), expense: sum(Kind::Saida) }
        })
        .collect();
    Report {
        income: rows.iter().map(|r| r.income).sum(),
        expense: rows.iter().map(|r| r.expense).sum(),
        categories: by_category(transactions.iter().filter(|t| t.kind == Kind::Saida && !t.savings)),
        rows,
        transactions,
    }
}
