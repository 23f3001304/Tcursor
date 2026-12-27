use super::super::kit::{Label, Sheet, GAP};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::Pen;

// Bars made of parts, one for every column of the table.
pub fn stacked(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let columns = s.rows.iter().map(|r| r.columns()).max().unwrap_or(1);
    let top = legend(pen, s, columns);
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
    let thick = (slot * s.plot.thick.unwrap_or(0.6).clamp(0.05, 1.0)).min(s.size * 2.6);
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
            match c == last {
                true => s.bar(pen, on, 0, tone.into()),
                false => pen.fill(on, 0.0, tone),
            }
            let text = s.say(r.at(c));
            if s.plot.numbers && s.wide(&text, s.size * 0.8) + s.size * 0.5 < to - at {
                let own = Label {
                    size: s.size * 0.8,
                    tone: s.upon(tone),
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
                ..s.label(&r.name, [x + names, mid], Side::Right)
            };
            s.put(pen, own);
        }
        if s.plot.numbers {
            let own = Label {
                alpha: seen,
                weight: 700,
                ..s.label(s.say(sum(i) * q), [at + s.size * 0.4, mid], Side::Left)
            };
            s.put(pen, own);
        }
    }
}

// The names of the parts with their colours, in one line. Answers how much height it took.
fn legend(pen: &mut Pen, s: &Sheet, columns: usize) -> f32 {
    let size = s.size * 0.86;
    let names = s.plot.columns.iter().take(columns);
    if names.len() < 2 {
        return 0.0;
    }
    let seen = (s.l.grown * 4.0).min(1.0);
    let (mut x, y) = (s.at[0], s.at[1] + size * 0.6);
    for (i, name) in names.enumerate() {
        let side = size * 0.62;
        let c = s.series(i);
        let was = pen.alpha;
        pen.alpha *= seen;
        pen.fill(
            [x, y - side / 2.0, x + side, y + side / 2.0],
            side * 0.25,
            c,
        );
        pen.alpha = was;
        let own = Label {
            size,
            tone: s.quiet,
            alpha: seen,
            ..s.label(name, [x + side * 1.5, y], Side::Left)
        };
        s.put(pen, own);
        x += side * 1.5 + s.wide(name, size) + size * 1.4;
    }
    size * 2.0
}
