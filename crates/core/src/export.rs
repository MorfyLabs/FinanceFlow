//! Exportação para CSV (abre certo no Excel em português) e PDF.

use crate::format::{date, money, number};
use crate::rules::Report;
use crate::Transaction;

fn cell(text: &str) -> String {
    // Um texto começando com = + - @ viraria fórmula na planilha.
    let guard = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    format!("\"{guard}{}\"", text.replace('"', "\"\""))
}

pub fn csv(transactions: &[Transaction]) -> String {
    let mut out = String::from("\u{feff}Data;Tipo;Categoria;Valor;Pago;Parcela;Mês;Observação\r\n");
    for t in transactions {
        let part = if t.installments > 1 { format!("{} de {}", t.installment, t.installments) } else { "-".into() };
        let fields = [
            cell(&date(t.date)),
            cell(t.kind.label()),
            cell(&t.category),
            number(t.amount),
            cell(if t.paid { "Sim" } else { "Não" }),
            cell(&part),
            cell(&t.month.short()),
            cell(&t.note),
        ];
        out.push_str(&fields.join(";"));
        out.push_str("\r\n");
    }
    out
}

const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN: f32 = 44.0;

/// Texto na codificação WinAnsi das fontes padrão do PDF, já escapado.
fn pdf_text(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for c in text.chars() {
        let byte = match c {
            '(' | ')' | '\\' => {
                out.push(b'\\');
                c as u8
            }
            ' '..='~' => c as u8,
            '\u{a0}'..='\u{ff}' => c as u32 as u8,
            '–' | '—' => b'-',
            _ => b'?',
        };
        out.push(byte);
    }
    out
}

/// Largura aproximada na Helvetica (o bastante para alinhar valores à direita e cortar textos).
fn width(text: &str, size: f32) -> f32 {
    let units: u32 = text
        .chars()
        .map(|c| match c {
            '0'..='9' | '$' => 556,
            '.' | ',' | ' ' | ':' | '/' | 'i' | 'l' | 'I' => 278,
            '-' | 'r' | 't' | 'f' => 333,
            'm' | 'M' | 'W' => 850,
            'A'..='Z' => 690,
            _ => 540,
        })
        .sum();
    units as f32 * size / 1000.0
}

fn fit(text: &str, size: f32, max: f32) -> String {
    if width(text, size) <= max {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() && width(&out, size) + width("...", size) > max {
        out.pop();
    }
    out + "..."
}

struct Pages {
    done: Vec<Vec<u8>>,
    page: Vec<u8>,
    y: f32,
}

impl Pages {
    fn text(&mut self, x: f32, size: f32, bold: bool, gray: f32, text: &str) {
        let font = if bold { "F2" } else { "F1" };
        self.page.extend(format!("BT {gray} g /{font} {size} Tf {x:.1} {:.1} Td (", self.y).bytes());
        self.page.extend(pdf_text(text));
        self.page.extend(b") Tj ET\n");
    }
    fn right(&mut self, x: f32, size: f32, bold: bool, gray: f32, text: &str) {
        self.text(x - width(text, size), size, bold, gray, text);
    }
    fn line(&mut self) {
        self.page.extend(format!("0.85 G 0.6 w {MARGIN} {:.1} m {} {:.1} l S\n", self.y, PAGE_W - MARGIN, self.y).bytes());
    }
    /// Desce `step`; abre outra página se não couber. Devolve `true` quando abriu.
    fn down(&mut self, step: f32) -> bool {
        self.y -= step;
        if self.y > MARGIN {
            return false;
        }
        self.done.push(std::mem::take(&mut self.page));
        self.y = PAGE_H - MARGIN - 12.0;
        true
    }
}

/// Relatório do período: totais, saídas por categoria e a lista completa.
pub fn pdf(title: &str, report: &Report) -> Vec<u8> {
    let right = PAGE_W - MARGIN;
    let mut p = Pages { done: Vec::new(), page: Vec::new(), y: PAGE_H - MARGIN - 18.0 };
    p.text(MARGIN, 20.0, true, 0.1, "FinanceFlow");
    p.right(right, 11.0, false, 0.4, title);
    p.down(14.0);
    p.line();
    p.down(26.0);
    for (i, (label, value)) in
        [("Entradas", report.income), ("Saídas", report.expense), ("Saldo do período", report.income - report.expense)].iter().enumerate()
    {
        let x = MARGIN + i as f32 * 170.0;
        p.text(x, 9.0, false, 0.45, label);
        p.y -= 17.0;
        p.text(x, 15.0, true, 0.1, &money(*value));
        p.y += 17.0;
    }
    p.down(48.0);
    if !report.categories.is_empty() {
        p.text(MARGIN, 12.0, true, 0.1, "Saídas por categoria");
        p.down(18.0);
        for (name, value) in &report.categories {
            p.text(MARGIN, 10.0, false, 0.2, &fit(name, 10.0, 360.0));
            p.right(right, 10.0, false, 0.2, &money(*value));
            p.down(15.0);
        }
        p.down(14.0);
    }
    let header = |p: &mut Pages| {
        for (x, label) in [(MARGIN, "Data"), (110.0, "Categoria"), (290.0, "Observação"), (430.0, "Status")] {
            p.text(x, 9.0, true, 0.35, label);
        }
        p.right(right, 9.0, true, 0.35, "Valor");
        p.down(6.0);
        p.line();
        p.down(13.0);
    };
    p.text(MARGIN, 12.0, true, 0.1, "Transações");
    p.down(18.0);
    header(&mut p);
    for t in &report.transactions {
        p.text(MARGIN, 9.0, false, 0.2, &date(t.date));
        let category =
            if t.installments > 1 { format!("{} ({}/{})", t.category, t.installment, t.installments) } else { t.category.clone() };
        p.text(110.0, 9.0, false, 0.2, &fit(&category, 9.0, 172.0));
        p.text(290.0, 9.0, false, 0.4, &fit(&t.note, 9.0, 132.0));
        p.text(430.0, 9.0, false, 0.4, if t.paid { "Pago" } else { "Pendente" });
        let sign = if t.kind == crate::Kind::Entrada { "+ " } else { "- " };
        p.right(right, 9.0, false, 0.1, &format!("{sign}{}", money(t.amount)));
        if p.down(14.0) {
            header(&mut p);
        }
    }
    p.done.push(std::mem::take(&mut p.page));
    assemble(&p.done)
}

fn assemble(pages: &[Vec<u8>]) -> Vec<u8> {
    // Objetos: 1 catálogo, 2 páginas, 3 e 4 fontes, depois um par (página, conteúdo) por página.
    let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 5 + i * 2)).collect();
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), pages.len()).into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec(),
    ];
    for (i, content) in pages.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W} {PAGE_H}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> \
                 /Contents {} 0 R >>",
                6 + i * 2
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend(content);
        stream.extend(b"endstream");
        objects.push(stream);
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).bytes());
        out.extend(object);
        out.extend(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").bytes());
    }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).bytes());
    out
}
