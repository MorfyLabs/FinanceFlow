//! Dinheiro e datas em português.

use crate::MONTH_NAMES;
use chrono::{Datelike, NaiveDate};

/// "1.234,56" (sem o símbolo).
pub fn number(cents: i64) -> String {
    let value = cents.unsigned_abs();
    let digits = (value / 100).to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    format!("{}{out},{:02}", if cents < 0 { "-" } else { "" }, value % 100)
}

/// "R$ 1.234,56"; negativo vira "-R$ 1.234,56".
pub fn money(cents: i64) -> String {
    let text = number(cents);
    match text.strip_prefix('-') {
        Some(rest) => format!("-R$ {rest}"),
        None => format!("R$ {text}"),
    }
}

/// Aceita "1234,56", "1.234,56", "1234.56" e "R$ 1.234". Devolve centavos.
pub fn parse_money(text: &str) -> Option<i64> {
    let clean: String = text.replace("R$", "").chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() || !clean.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    let decimal = match clean.rfind(',') {
        Some(i) => Some(i),
        // Sem vírgula, um único ponto seguido de 1 ou 2 algarismos é o separador decimal.
        None => clean.rfind('.').filter(|&i| clean.matches('.').count() == 1 && clean.len() - i - 1 <= 2),
    };
    let (whole, cents) = match decimal {
        Some(i) => (&clean[..i], &clean[i + 1..]),
        None => (clean.as_str(), ""),
    };
    if cents.len() > 2 || cents.contains(['.', ',']) || whole.contains(',') {
        return None;
    }
    let whole: String = whole.chars().filter(char::is_ascii_digit).collect();
    if whole.is_empty() && cents.is_empty() || whole.len() > 12 {
        return None;
    }
    let whole: i64 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let cents: i64 = match cents.len() {
        0 => 0,
        1 => cents.parse::<i64>().ok()? * 10,
        _ => cents.parse().ok()?,
    };
    Some(whole * 100 + cents)
}

/// "07/03/2026".
pub fn date(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

/// "07 de março".
pub fn day_month(date: NaiveDate) -> String {
    format!("{:02} de {}", date.day(), MONTH_NAMES[date.month0() as usize].to_lowercase())
}

/// Lê "dd/mm/aaaa" (ou "dd/mm/aa").
pub fn parse_date(text: &str) -> Option<NaiveDate> {
    let mut parts = text.trim().split('/');
    let day: u32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let mut year: i32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    if year < 100 {
        year += 2000;
    }
    NaiveDate::from_ymd_opt(year, month, day).filter(|_| (1970..=2200).contains(&year))
}

/// Quantidades são guardadas em milésimos: 1500 é "1,5".
pub fn quantity(milli: i64) -> String {
    let text = number(milli / 10);
    let rest = (milli % 10).abs();
    let full = if rest == 0 { text } else { format!("{text}{rest}") };
    full.trim_end_matches('0').trim_end_matches(',').to_string()
}

/// Lê "3", "1,5" ou "0,250" (até três casas). Devolve milésimos.
pub fn parse_quantity(text: &str) -> Option<i64> {
    let clean = text.trim().replace(',', ".");
    let (whole, decimals) = clean.split_once('.').unwrap_or((&clean, ""));
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    if whole.len() > 9 || decimals.len() > 3 || !digits(whole) || !digits(decimals) || whole.is_empty() && decimals.is_empty() {
        return None;
    }
    let whole: i64 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let decimals: i64 = format!("{decimals:0<3}").parse().ok()?;
    Some(whole * 1000 + decimals)
}
