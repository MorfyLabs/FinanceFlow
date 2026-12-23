//! Dados e regras do FinanceFlow. Dinheiro é sempre `i64` em centavos.

pub mod db;
pub mod export;
pub mod format;
pub mod rules;
pub mod store;

use chrono::{Datelike, NaiveDate};

pub const MONTH_NAMES: [&str; 12] =
    ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];

/// Mês de referência: `ano * 12 + mês - 1`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Month(pub i32);

impl Month {
    pub fn new(year: i32, month: u32) -> Self {
        Month(year * 12 + month.clamp(1, 12) as i32 - 1)
    }
    pub fn of(date: NaiveDate) -> Self {
        Month::new(date.year(), date.month())
    }
    pub fn year(self) -> i32 {
        self.0.div_euclid(12)
    }
    /// 1 a 12.
    pub fn month(self) -> u32 {
        self.0.rem_euclid(12) as u32 + 1
    }
    pub fn add(self, months: i32) -> Self {
        Month(self.0 + months)
    }
    pub fn name(self) -> &'static str {
        MONTH_NAMES[self.month() as usize - 1]
    }
    /// "Dezembro de 2026".
    pub fn label(self) -> String {
        format!("{} de {}", self.name(), self.year())
    }
    /// "Dez/26".
    pub fn short(self) -> String {
        format!("{}/{:02}", self.name().chars().take(3).collect::<String>(), self.year().rem_euclid(100))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Entrada,
    Saida,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Entrada => "Entrada",
            Kind::Saida => "Saída",
        }
    }
    pub(crate) fn code(self) -> i64 {
        match self {
            Kind::Entrada => 0,
            Kind::Saida => 1,
        }
    }
    pub(crate) fn from_code(code: i64) -> Self {
        if code == 0 { Kind::Entrada } else { Kind::Saida }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: Kind,
    /// As duas categorias de poupança, que ficam fora de entradas e saídas.
    pub savings: bool,
    /// Usada pelo próprio programa (poupança, vendas, compras): não pode ser removida.
    pub system: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Transaction {
    pub id: i64,
    pub kind: Kind,
    pub category_id: i64,
    pub category: String,
    pub savings: bool,
    pub amount: i64,
    pub date: NaiveDate,
    pub month: Month,
    pub note: String,
    pub paid: bool,
    pub installment: u32,
    pub installments: u32,
    /// Liga as parcelas de uma mesma compra.
    pub group: Option<i64>,
    /// A venda ou compra que gerou o lançamento.
    pub order: Option<i64>,
}

/// O que o formulário entrega. `amount` é o valor de cada parcela.
#[derive(Clone, Debug)]
pub struct NewTransaction {
    pub category_id: i64,
    pub amount: i64,
    pub date: NaiveDate,
    pub month: Month,
    pub note: String,
    pub paid: bool,
    pub installments: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Period {
    Mensal,
    Trimestral,
    Anual,
}

impl Period {
    pub fn label(self) -> &'static str {
        match self {
            Period::Mensal => "Mensal",
            Period::Trimestral => "Trimestral",
            Period::Anual => "Anual",
        }
    }
    pub(crate) fn code(self) -> i64 {
        match self {
            Period::Mensal => 0,
            Period::Trimestral => 1,
            Period::Anual => 2,
        }
    }
    pub(crate) fn from_code(code: i64) -> Self {
        match code {
            0 => Period::Mensal,
            1 => Period::Trimestral,
            _ => Period::Anual,
        }
    }
    /// Os meses cobertos. `index`: mês (1 a 12) ou trimestre (1 a 4); ignorado no anual.
    pub fn months(self, year: i32, index: u32) -> Vec<Month> {
        match self {
            Period::Mensal => vec![Month::new(year, index)],
            Period::Trimestral => {
                let first = Month::new(year, (index.clamp(1, 4) - 1) * 3 + 1);
                (0..3).map(|i| first.add(i)).collect()
            }
            Period::Anual => (1..=12).map(|m| Month::new(year, m)).collect(),
        }
    }
    /// "Março de 2026", "2º trimestre de 2026" ou "2026".
    pub fn describe(self, year: i32, index: u32) -> String {
        match self {
            Period::Mensal => Month::new(year, index).label(),
            Period::Trimestral => format!("{index}º trimestre de {year}"),
            Period::Anual => year.to_string(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Budget {
    pub id: i64,
    pub category_id: i64,
    pub category: String,
    pub limit: i64,
    pub period: Period,
    pub year: i32,
    pub index: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Soma o saldo dos meses anteriores ao saldo em conta.
    pub carry_over: bool,
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { carry_over: false, dark: true }
    }
}
