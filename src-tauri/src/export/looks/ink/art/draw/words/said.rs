use crate::edit::art::braces::{bits, Bit};
use crate::edit::art::row::Row;
use crate::export::looks::ink::art::live::Live;

// 12345.678 as "12,345.7": with a comma for every thousand and so many digits after the point.
pub fn number(v: f32, digits: usize) -> String {
    let text = format!("{:.*}", digits, v.abs());
    let (whole, rest) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    if v < 0.0 && text.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
        out.push('-');
    }
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out.push('.');
        out += rest;
    }
    out
}

fn digits(said: &str) -> usize {
    said.trim()
        .split_once('.')
        .map_or(0, |(_, d)| d.len().min(4))
}

// `plain` leaves the commas out, as in a year. As many zeros as figures do the same and keep all of these places.
fn styled(v: f32, how: &str, usual: usize) -> String {
    let how = how.trim();
    if how == "plain" {
        return number(v, 0).replace(',', "");
    }
    if how.len() > 1 && how.len() < 9 && how.bytes().all(|b| b == b'0') {
        return format!("{:0wide$.0}", v, wide = how.len());
    }
    number(v, how.parse().unwrap_or(usual).min(6))
}

// A text with its braces filled in for this moment: {0>128}, {name}, {note}, {v} and any formula. {{ is a brace.
pub fn said(text: &str, l: &Live) -> String {
    // INVARIANT: a moving page is drawn twice, and two different numbers would lie over each other.
    let l = &l.still();
    let mut out = String::new();
    let row = |f: fn(&Row) -> &str| l.row.map_or("", f).to_string();
    for bit in bits(text) {
        let inside = match bit {
            Bit::Plain(as_it_is) => {
                out += as_it_is;
                continue;
            }
            Bit::Inside(inside) => inside,
        };
        out += &match inside {
            "name" => row(|r| &r.name),
            "note" => row(|r| &r.note),
            own if own.contains('>') => {
                let (own, how) = own.rsplit_once(':').unwrap_or((own, ""));
                let (a, b) = own.split_once('>').unwrap_or_default();
                let read = |s: &str| s.trim().replace(',', "").parse::<f32>().unwrap_or(0.0);
                let v = read(a) + (read(b) - read(a)) * counted(l);
                styled(v, how, digits(a).max(digits(b)))
            }
            own => {
                let (formula, how) = own.rsplit_once(':').unwrap_or((own, ""));
                let v = l.say(formula);
                let whole = (v - v.round()).abs() < 1e-3;
                let usual = if whole { 0 } else { 1 };
                styled(v, how, usual)
            }
        };
    }
    out
}

fn counted(l: &Live) -> f32 {
    1.0 - (1.0 - l.grown.clamp(0.0, 1.0)).powi(3)
}
