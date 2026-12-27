use crate::edit::art::part::Part;
use crate::edit::words::ink::{Face, Side};
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::places::size;
use crate::export::looks::ink::free::set::style;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::{Style, Text};
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::{Edge, Pen};

const ROWS: usize = 12;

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

// A text with its braces filled in for this moment: {0>128}, {name}, {note}, {v} and any formula.
pub fn said(text: &str, l: &Live) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((plain, after)) = rest.split_once('{') {
        out += plain;
        let Some((inside, more)) = after.split_once('}') else {
            rest = after;
            break;
        };
        rest = more;
        let row = |f: fn(&crate::edit::art::row::Row) -> &str| l.row.map_or("", f).to_string();
        out += &match inside.trim() {
            "name" => row(|r| &r.name),
            "note" => row(|r| &r.note),
            own if own.contains('>') => {
                let (a, b) = own.split_once('>').unwrap_or_default();
                let read = |s: &str| s.trim().replace(',', "").parse::<f32>().unwrap_or(0.0);
                let v = read(a) + (read(b) - read(a)) * counted(l);
                number(v, digits(a).max(digits(b)))
            }
            own => {
                let (formula, n) = own.rsplit_once(':').unwrap_or((own, ""));
                let v = l.say(formula);
                let whole = (v - v.round()).abs() < 1e-3;
                let usual = if whole { 0 } else { 1 };
                number(v, n.trim().parse().unwrap_or(usual).min(6))
            }
        };
    }
    out + rest
}

fn counted(l: &Live) -> f32 {
    1.0 - (1.0 - l.grown.clamp(0.0, 1.0)).powi(3)
}

// Large letters stand closer together than small ones, or their words would fall apart.
pub fn face(font: &str, weight: u16, size: f32) -> Style {
    let large = ((size - 40.0) / 100.0).clamp(0.0, 1.0);
    spaced(font, weight, -0.004 - 0.02 * large)
}

pub fn spaced(font: &str, weight: u16, space: f32) -> Style {
    style(&Face {
        font: font.into(),
        weight,
        space: if font == "typewriter" { 0.0 } else { space },
        leap: 1.18,
        ..Face::default()
    })
}

pub fn font<'a>(l: &Live<'a>, own: &'a str) -> &'a str {
    let dressed = crate::edit::art::ready::styles::style(&l.art.style);
    let all = [own, &l.art.font, dressed.map_or("rounded", |s| &s.font)];
    all.into_iter().find(|f| !f.is_empty()).unwrap_or("rounded")
}

pub struct Line<'a> {
    pub text: &'a str,
    pub style: Style,
    pub size: f32,
    pub side: Side,
    // The room it has. With no height it takes what it needs.
    pub wide: Option<f32>,
    pub high: Option<f32>,
}

// The words at x, y: the left, middle or right of their lines, and the middle of their height. INVARIANT: they
// are set as large as they are on the page, or their letters would be kept too coarse for it.
pub fn write(pen: &mut Pen, w: &Line, [x, y]: [f32; 2], p: Paint, shade: f32) {
    let k = pen.grows().max(1e-3);
    let align = match w.side {
        Side::Left => Align::Left,
        Side::Middle => Align::Middle,
        Side::Right => Align::Right,
    };
    let lines: Vec<&str> = w.text.lines().filter(|t| !t.trim().is_empty()).collect();
    if lines.is_empty() {
        return;
    }
    let mut size = w.size * k;
    let set = |size: f32| -> Vec<Block> {
        let one = |t: &&str| {
            let text = Text::new(w.style, t);
            // Another line comes before smaller letters, so texts side by side keep one size.
            let plain = w
                .wide
                .map(|wide| Block::at(text.clone(), size, (wide * k).max(1.0), align));
            let fits =
                |b: &Block| b.size >= size * 0.999 && w.high.is_none_or(|h| b.high <= h * k * 1.02);
            match w.wide.filter(|_| !plain.as_ref().is_some_and(fits)) {
                Some(wide) => {
                    let room = Room {
                        wide: (wide * k).max(1.0),
                        high: w.high.map_or(f32::MAX, |h| h * k),
                        rows: ROWS,
                    };
                    Block::fit(text, size, room, align)
                }
                None => plain.unwrap_or_else(|| Block::at(text, size, f32::MAX, align)),
            }
        };
        lines.iter().map(one).collect()
    };
    let mut blocks = set(size);
    let high = |all: &[Block]| all.iter().map(|b| b.high).sum::<f32>();
    let least = blocks.iter().map(|b| b.size).fold(size, f32::min);
    let much = w
        .high
        .map_or(1.0, |h| (h * k / high(&blocks).max(1.0)).min(1.0));
    if least * much < size * 0.999 {
        size = least * much;
        blocks = set(size);
    }
    let mut top = -high(&blocks) / 2.0;
    pen.apart(|pen| {
        pen.shift(x, y);
        pen.scale(1.0 / k, 1.0 / k);
        let into = |q: [f32; 2]| [(q[0] - x) * k, (q[1] - y) * k];
        let p = Paint {
            from: into(p.from),
            to: into(p.to),
            ..p
        };
        for b in blocks {
            let b = pen.adopt(b);
            let mid = top + b.high / 2.0;
            top += b.high;
            if shade > 0.0 {
                let soft = Paint::from([0.02, 0.04, 0.09]).thin(0.7 * shade * p.alphas[0]);
                pen.some(
                    &b,
                    0..b.spots.len(),
                    0.0,
                    mid + b.size * 0.04,
                    Edge::soft(b.size * 0.14),
                    soft,
                );
            }
            pen.write(&b, 0.0, mid, p);
        }
    });
}

// How wide these words are at this size.
pub fn wide(text: &str, style: Style, size: f32) -> f32 {
    let one = |t: &str| Block::at(Text::new(style, t), size.max(0.1), f32::MAX, Align::Left).wide;
    text.lines().map(one).fold(0.0, f32::max)
}

pub fn part(pen: &mut Pen, p: &Part, l: &Live, paint: Paint, shade: f32) {
    let text = said(&p.text, l);
    let (x, y) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
    let (w, h) = (
        p.w.as_ref().map(|n| l.num(n)),
        p.h.as_ref().map(|n| l.num(n)),
    );
    let side = p.side.unwrap_or(if w.is_some() {
        Side::Left
    } else {
        Side::Middle
    });
    let at = match (side, w) {
        (Side::Middle, Some(w)) => x + w / 2.0,
        (Side::Right, Some(w)) => x + w,
        _ => x,
    };
    let line = Line {
        text: &text,
        style: face(font(l, &p.font), p.weight.unwrap_or(650), size(p, l)),
        size: size(p, l),
        side,
        wide: w,
        high: h,
    };
    let mid = y + h.unwrap_or(0.0) / 2.0;
    write(pen, &line, [at, mid], paint, shade);
}
