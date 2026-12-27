pub mod dots;
pub mod heat;
pub mod slope;

use super::kit::{Label, Sheet};
use super::scale::{apart, ends, scale, Field};
use crate::edit::art::part::chart::Chart;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::draw::line::between;
use crate::export::looks::ink::art::draw::line::long as length;
use crate::export::looks::ink::pen::paint::{Paint, Rgb};
use crate::export::looks::ink::pen::Pen;

// How strong the field under a line is at its top.
const FIELD: f32 = 0.42;

fn tone(s: &Sheet, i: usize) -> Rgb {
    if s.rows.len() == 1 {
        s.tone(s.rows[0])
    } else {
        s.own(i)
    }
}

// Lines over time, one for each row, that draw themselves from the left. Their names and last numbers stand at
// their ends.
pub fn lines(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    // One column of numbers is one line whose periods are the rows.
    let turned = s.rows.iter().all(|r| r.columns() < 2);
    if turned {
        return single(pen, s);
    }
    let columns = s.rows.iter().map(|r| r.columns()).max().unwrap_or(2);
    let names: Vec<&str> = s.rows.iter().map(|r| r.name.as_str()).collect();
    let values: Vec<Vec<f32>> = s
        .rows
        .iter()
        .map(|r| (0..r.columns()).map(|c| r.at(c)).collect())
        .collect();
    let ends = ends(s, columns);
    let left = match s.plot.grid {
        true => {
            s.wide(&s.say(ends[1]), s.size * 0.78)
                .max(s.wide(&s.say(ends[0]), s.size * 0.78))
                + s.size * 0.6
        }
        false => 0.0,
    };
    let texts: Vec<String> = names
        .iter()
        .zip(&values)
        .map(|(n, v)| match (s.plot.names, s.plot.numbers) {
            (true, true) => format!("{n} {}", s.say(v[v.len() - 1])),
            (true, false) => n.to_string(),
            (false, true) => s.say(v[v.len() - 1]),
            _ => String::new(),
        })
        .collect();
    let right = texts
        .iter()
        .map(|t| s.wide(t, s.size * 0.92))
        .fold(0.0, f32::max)
        .min(w * 0.36)
        + s.size * 0.9;
    let low = if s.plot.columns.is_empty() {
        s.size * 0.4
    } else {
        s.size * 1.7
    };
    let f = Field {
        on: [
            x + left,
            y + s.size * 0.4,
            (w - left - right).max(1.0),
            (h - low - s.size * 0.4).max(1.0),
        ],
        ends,
        columns,
    };
    scale(pen, s, &f);
    let mut heights: Vec<f32> = values
        .iter()
        .map(|v| f.at(v.len() - 1, v[v.len() - 1])[1])
        .collect();
    apart(&mut heights, s.size * 1.15, f.on[1], f.on[1] + f.on[3]);
    // Those it is about lie on top of the others.
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by_key(|i| s.is_focus(s.rows[*i]));
    for i in order {
        let points: Vec<P2> = values[i]
            .iter()
            .enumerate()
            .map(|(c, v)| f.at(c, *v))
            .collect();
        let c = tone(s, i);
        let strong = !s.focused() || s.is_focus(s.rows[i]);
        let q = s.grown(i, values.len());
        one(pen, s, &f, &points, c, strong, q);
        if q > 0.7 && !texts[i].is_empty() {
            let own = Label {
                size: s.size * 0.92,
                tone: if strong { s.ink } else { s.quiet },
                alpha: (q - 0.7) / 0.3,
                weight: if strong { 700 } else { 550 },
                wide: Some(right),
                ..s.label(
                    &texts[i],
                    [f.on[0] + f.on[2] + s.size * 0.6, heights[i]],
                    Side::Left,
                )
            };
            s.put(pen, own);
        }
    }
    if let Some(m) = &s.plot.mark {
        let at = f.at(0, m.value)[1];
        s.mark(
            pen,
            m,
            [[f.on[0], at], [f.on[0] + f.on[2], at]],
            [f.on[0] + s.size * 0.2, at - s.size * 0.7],
            Side::Left,
        );
    }
}

fn one(pen: &mut Pen, s: &Sheet, f: &Field, points: &[P2], c: Rgb, strong: bool, q: f32) {
    let all = length(points);
    let seen = between(points, 0.0, all * q);
    let Some(&end) = seen.last() else { return };
    let wide = (s.size * 0.16).clamp(3.0, 9.0) * if strong { 1.0 } else { 0.6 };
    let ground = f.at(0, f.ends[0].max(0.0).min(f.ends[1]))[1];
    if s.plot.kind == Chart::Area {
        let top = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let much = if strong { FIELD } else { FIELD * 0.4 };
        pen.under(
            &seen,
            ground,
            Paint::two((c, much), (c, much * 0.12), [0.0, top], [0.0, ground]),
        );
    }
    pen.line(&seen, wide, c);
    if strong {
        pen.dot(end, wide * 1.7, c);
    }
}

// One line whose periods are the names of the rows.
fn single(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let values: Vec<f32> = s.rows.iter().map(|r| r.value).collect();
    let ends = ends(s, 1);
    let left = match s.plot.grid {
        true => s.wide(&s.say(ends[1]), s.size * 0.78) + s.size * 0.6,
        false => s.size * 0.6,
    };
    let right = if s.plot.numbers {
        s.wide(&s.say(values[n - 1]), s.size * 1.2) + s.size
    } else {
        s.size * 0.6
    };
    let named = s.plot.names && s.rows.iter().any(|r| !r.name.is_empty());
    let low = if named { s.size * 1.7 } else { s.size * 0.4 };
    let f = Field {
        on: [
            x + left,
            y + s.size * 0.8,
            (w - left - right).max(1.0),
            (h - low - s.size * 0.8).max(1.0),
        ],
        ends,
        columns: n,
    };
    let plot = crate::edit::art::part::chart::Plot {
        columns: s
            .rows
            .iter()
            .map(|r| r.name.clone())
            .filter(|_| named)
            .collect(),
        ..s.plot.clone()
    };
    let own = Sheet {
        plot: &plot,
        rows: s.rows.clone(),
        ..*s
    };
    scale(pen, &own, &f);
    let points: Vec<P2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| f.at(i, *v))
        .collect();
    let q = s.grown(0, 1);
    let c = s.l.ink("accent");
    one(pen, s, &f, &points, c, true, q);
    // The number goes with the head of the line; those of the focus stay where it passed them.
    if s.plot.numbers {
        let at = q * (n - 1) as f32;
        let (i, part) = ((at as usize).min(n - 1), at.fract());
        let next = values[(i + 1).min(n - 1)];
        let v = values[i] + (next - values[i]) * part;
        let end = between(&points, 0.0, length(&points) * q);
        let end = end.last().copied().unwrap_or(points[0]);
        let own = Label {
            size: s.size * 1.2,
            weight: 750,
            ..s.label(s.say(v), [end[0] + s.size * 0.6, end[1]], Side::Left)
        };
        s.put(pen, own);
    }
    for (i, r) in s
        .rows
        .iter()
        .enumerate()
        .filter(|(i, r)| *i < n - 1 && s.is_focus(r))
    {
        let seen = ((q * (n - 1) as f32 - i as f32) * 2.0).clamp(0.0, 1.0);
        let up = i == 0 || values[i] >= values[i - 1];
        let at = [
            points[i][0],
            points[i][1] + s.size * if up { -1.0 } else { 1.0 },
        ];
        pen.dot(points[i], s.size * 0.26 * seen, c);
        let own = Label {
            alpha: seen,
            weight: 700,
            ..s.label(s.say(r.value), at, Side::Middle)
        };
        s.put(pen, own);
    }
    if let Some(m) = &s.plot.mark {
        let at = f.at(0, m.value)[1];
        s.mark(
            pen,
            m,
            [[f.on[0], at], [f.on[0] + f.on[2], at]],
            [f.on[0] + s.size * 0.2, at - s.size * 0.7],
            Side::Left,
        );
    }
}
