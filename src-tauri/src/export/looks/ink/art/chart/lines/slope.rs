use super::super::kit::{Label, Sheet};
use super::apart;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::draw::line::between;
use crate::export::looks::ink::art::draw::line::long as length;
use crate::export::looks::ink::pen::Pen;

// Before and after: one straight line for each row between two times.
pub fn slope(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let two: Vec<[f32; 2]> = s
        .rows
        .iter()
        .map(|r| [r.value, r.at(r.columns() - 1)])
        .collect();
    let all = || two.iter().flatten().copied();
    let lo = s.plot.least.unwrap_or(all().fold(f32::MAX, f32::min));
    let hi = s
        .plot
        .most
        .unwrap_or(all().fold(f32::MIN, f32::max))
        .max(lo + 1e-6);
    let head = if s.plot.columns.len() > 1 {
        s.size * 1.8
    } else {
        0.0
    };
    let texts: Vec<[String; 2]> = (0..n)
        .map(|i| {
            let name = if s.plot.names {
                s.rows[i].name.as_str()
            } else {
                ""
            };
            [
                format!("{name} {}", s.say(two[i][0])),
                format!("{} {name}", s.say(two[i][1])),
            ]
        })
        .collect();
    let wide = |k: usize| {
        let all = texts.iter().map(|t| s.wide(t[k].trim(), s.size));
        all.fold(0.0, f32::max).min(w * 0.36) + s.size * 0.8
    };
    let (left, right) = (x + wide(0), x + w - wide(1));
    let (top, low) = (y + head + s.size * 0.7, y + h - s.size * 0.7);
    let on = |v: f32| low - (low - top) * (v - lo) / (hi - lo);
    let mut heights: [Vec<f32>; 2] = [0, 1].map(|k| two.iter().map(|v| on(v[k])).collect());
    heights
        .iter_mut()
        .for_each(|h| apart(h, s.size * 1.15, top, low));
    let seen = (s.l.grown * 4.0).min(1.0);
    for (at, name) in [(left, 0), (right, 1)] {
        s.hairline(pen, [at, y + head], [at, y + h]);
        let last = s.plot.columns.len().saturating_sub(1);
        if let Some(name) = s.plot.columns.get(name * last).filter(|_| head > 0.0) {
            let own = Label {
                tone: s.quiet,
                alpha: seen,
                ..s.label(name, [at, y + s.size * 0.7], Side::Middle)
            };
            s.put(pen, own);
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|i| s.is_focus(s.rows[*i]));
    for i in order {
        let (r, q, c) = (s.rows[i], s.grown(i, n), s.own(i));
        let strong = !s.focused() || s.is_focus(r);
        let line: [P2; 2] = [[left, on(two[i][0])], [right, on(two[i][1])]];
        let drawn = between(&line, 0.0, length(&line) * q);
        let Some(&end) = drawn.last() else { continue };
        let wide = (s.size * 0.15).clamp(3.0, 8.0) * if strong { 1.0 } else { 0.6 };
        pen.line(&drawn, wide, c);
        pen.dot(line[0], wide * 1.7, c);
        pen.dot(end, wide * 1.7, c);
        let looks = |alpha: f32, text, at, side| Label {
            tone: s.word(r),
            alpha,
            weight: if strong { 700 } else { 550 },
            ..s.label(text, at, side)
        };
        let air = s.size * 0.6;
        s.put(
            pen,
            looks(
                (q * 4.0).min(1.0),
                texts[i][0].trim(),
                [left - air, heights[0][i]],
                Side::Right,
            ),
        );
        let late = ((q - 0.75) * 4.0).clamp(0.0, 1.0);
        s.put(
            pen,
            looks(
                late,
                texts[i][1].trim(),
                [right + air, heights[1][i]],
                Side::Left,
            ),
        );
    }
}
