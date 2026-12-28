use super::super::kit::{Label, Sheet, GAP, SMALL};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

// Bars made of parts, one for every column of the table.
pub fn stacked(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let columns = s.rows.iter().map(|r| r.columns()).max().unwrap_or(1);
    let named = s.plot.columns.len() >= columns && columns > 1;
    let top = if named { s.size * 1.2 } else { 0.0 };
    let slot = (h - top) / n as f32;
    let names = s.names(0.34);
    let air = if names > 0.0 { s.size * 0.7 } else { 0.0 };
    let sum = |i: usize| -> f32 { (0..columns).map(|c| s.rows[i].at(c).max(0.0)).sum() };
    let most = (0..n).map(sum).fold(1e-6, f32::max);
    let most = s.plot.most.unwrap_or(most).max(1e-6);
    let numbers = match s.plot.numbers {
        true => {
            (0..n)
                .map(|i| s.wide(&s.say(sum(i)), s.size))
                .fold(0.0, f32::max)
                + s.size * 0.6
        }
        false => 0.0,
    };
    let from = x + names + air;
    let long = (w - names - air - numbers).max(1.0);
    let thick = (slot * s.plot.thick.unwrap_or(0.66).clamp(0.05, 1.0)).min(s.size * 3.2);
    if named {
        let widths = (0..columns).map(|c| long * s.rows[0].at(c).max(0.0) / most);
        let starts: Vec<f32> = widths
            .scan(from, |at, w| Some(std::mem::replace(at, *at + w)))
            .collect();
        let mid = y + top + slot / 2.0 - thick / 2.0;
        over(pen, s, &starts, mid - s.size * 0.98, x + w);
    }
    for (i, r) in s.rows.iter().enumerate() {
        let (q, mid) = (s.grown(i, n), y + top + slot * (i as f32 + 0.5));
        let seen = (q * 4.0).min(1.0);
        let mut at = from;
        let last = (0..columns).rev().find(|c| r.at(*c) > 0.0).unwrap_or(0);
        for c in 0..columns {
            let own = long * r.at(c).max(0.0) / most * q;
            if own <= 0.0 {
                continue;
            }
            let to = at + own - if c == last { 0.0 } else { GAP.min(own * 0.4) };
            let on = [at, mid - thick / 2.0, to, mid + thick / 2.0];
            let tone = s.series(c);
            pen.fill(on, 0.0, tone);
            let text = s.say(r.at(c));
            if s.plot.numbers && s.wide(&text, s.size * 0.8) + s.size * 0.5 < to - at {
                let own = Label {
                    size: s.size * 0.8,
                    tone: s.upon(tone),
                    weight: 560,
                    alpha: ((q - 0.6) / 0.4).clamp(0.0, 1.0),
                    ..s.label(&text, [(at + to) / 2.0, mid], Side::Middle)
                };
                s.put(pen, own);
            }
            at += own;
        }
        if names > 0.0 {
            let own = Label {
                tone: s.word(r),
                alpha: seen,
                wide: Some(names + 1.0),
                ..s.label(&r.name, [x, mid], Side::Left)
            };
            s.put(pen, own);
        }
        if s.plot.numbers {
            let own = Label {
                alpha: seen,
                weight: 620,
                ..s.label(s.say(sum(i) * q), [at + s.size * 0.4, mid], Side::Left)
            };
            s.put(pen, own);
        }
    }
}

// Over the first bar, where its parts begin, stand their names. What is longer than its part moves the next one on, and
// none goes beyond `end`.
fn over(pen: &mut Pen, s: &Sheet, starts: &[f32], y: f32, end: f32) {
    let mut free = f32::MIN;
    for (c, (name, from)) in s.plot.columns.iter().zip(starts).enumerate() {
        let wide = s.wide(name, s.size * SMALL);
        let left = from.max(free).min(end - wide);
        let name = Label {
            tone: s.ink,
            weight: 560,
            ..s.small(name, [left, y], Side::Left)
        };
        let seen = name.alpha;
        s.put(pen, name);
        let (low, c) = (y + s.size * 0.95, s.series(c));
        pen.line(
            &[[*from + 1.0, y + s.size * 0.5], [*from + 1.0, low]],
            2.0,
            Paint::from(c).thin(seen),
        );
        free = left + wide + s.size * 0.7;
    }
}
