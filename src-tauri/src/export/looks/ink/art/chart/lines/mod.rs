pub mod dots;
pub mod heat;
mod single;
pub mod slope;

use super::kit::{Label, Sheet, SMALL};
use super::scale::{apart, ends, left, scale, Field};
use crate::edit::art::part::chart::Chart;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::draw::line::between;
use crate::export::looks::ink::art::draw::line::long as length;
use crate::export::looks::ink::pen::paint::{Paint, Rgb};
use crate::export::looks::ink::pen::Pen;

// How strong the field under a line is at its top.
const FIELD: f32 = 0.34;
// How large the last number of a line is beside its name.
const BIG: f32 = 1.35;

fn tone(s: &Sheet, i: usize) -> Rgb {
    if s.rows.len() == 1 {
        s.tone(s.rows[0])
    } else {
        s.own(i)
    }
}

// Lines over time, one for each row, that draw themselves from the left. Their last numbers and their names stand at
// their ends, one over the other when there is room.
pub fn lines(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    // One column of numbers is one line whose periods are the rows.
    if s.rows.iter().all(|r| r.columns() < 2) {
        return single::single(pen, s);
    }
    let n = s.rows.len();
    let columns = s.rows.iter().map(|r| r.columns()).max().unwrap_or(2);
    let ends = ends(s, columns);
    let (left, both) = (left(s, ends), s.plot.names && s.plot.numbers);
    let tall = both && h / n as f32 > s.size * 3.2;
    let last = |i: usize| s.say(s.rows[i].at(s.rows[i].columns() - 1));
    let one = |i: usize| match (s.plot.names, s.plot.numbers) {
        (true, true) => format!("{} {}", last(i), s.rows[i].name),
        (true, false) => s.rows[i].name.clone(),
        (false, true) => last(i),
        _ => String::new(),
    };
    let wide = |i: usize| match tall {
        true => s
            .wide(&s.rows[i].name, s.size * 0.8)
            .max(s.wide(&last(i), s.size * BIG)),
        false => s.wide(&one(i), s.size * 0.86),
    };
    let right = (0..n).map(wide).fold(0.0, f32::max).min(w * 0.36) + s.size * 0.8;
    let low = if s.plot.columns.is_empty() {
        s.size * 0.4
    } else {
        s.size * 1.4
    };
    let on = [
        x + left,
        y + s.size * 0.4,
        w - left - right,
        h - low - s.size * 0.4,
    ];
    let f = Field {
        on: on.map(|v| v.max(1.0)),
        ends,
        columns,
    };
    scale(pen, s, &f);
    let height = |i: usize| f.at(0, s.rows[i].at(s.rows[i].columns() - 1))[1];
    let mut heights: Vec<f32> = (0..n).map(height).collect();
    let room = s.size * if tall { 2.4 } else { 1.05 };
    apart(&mut heights, room, f.on[1], f.on[1] + f.on[3]);
    // Those it is about lie on top of the others.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|i| s.is_focus(s.rows[*i]));
    for i in order {
        let r = s.rows[i];
        let points: Vec<P2> = (0..r.columns()).map(|c| f.at(c, r.at(c))).collect();
        let strong = !s.focused() || s.is_focus(r);
        let q = s.grown(i, n);
        line(pen, s, &f, &points, tone(s, i), strong, q);
        let alpha = ((q - 0.7) / 0.3).clamp(0.0, 1.0);
        let at = [f.on[0] + f.on[2] + s.size * 0.6, heights[i]];
        let words = |text: String, size: f32, at: P2| Label {
            size,
            tone: if strong { s.ink } else { s.quiet },
            alpha,
            weight: if strong { 620 } else { 480 },
            wide: Some(right),
            ..s.label(text, at, Side::Left)
        };
        if tall {
            s.put(
                pen,
                words(last(i), s.size * BIG, [at[0], at[1] - s.size * 0.3]),
            );
            let name = words(r.name.clone(), s.size * 0.8, [at[0], at[1] + s.size * 0.72]);
            s.put(
                pen,
                Label {
                    weight: 520,
                    ..name
                },
            );
        } else if !one(i).is_empty() {
            s.put(pen, words(one(i), s.size * 0.86, at));
        }
    }
    limit(pen, s, &f);
}

// The line of an average or a goal, with its name over its beginning.
fn limit(pen: &mut Pen, s: &Sheet, f: &Field) {
    let Some(m) = &s.plot.mark else { return };
    let at = f.at(0, m.value)[1];
    let way = [[f.on[0], at], [f.on[0] + f.on[2], at]];
    s.mark(pen, m, way, [f.on[0], at - s.size * SMALL], Side::Left);
}

fn line(pen: &mut Pen, s: &Sheet, f: &Field, points: &[P2], c: Rgb, strong: bool, q: f32) {
    let seen = between(points, 0.0, length(points) * q);
    let Some(&end) = seen.last() else { return };
    let wide = (s.size * 0.15).clamp(2.5, 8.0) * if strong { 1.0 } else { 0.45 };
    let ground = f.at(0, f.ends[0].max(0.0).min(f.ends[1]))[1];
    if s.plot.kind == Chart::Area {
        let top = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let much = if strong { FIELD } else { FIELD * 0.4 };
        let paint = Paint::two((c, much), (c, 0.0), [0.0, top], [0.0, ground]);
        pen.under(&seen, ground, paint);
    }
    pen.line(&seen, wide, c);
    if strong {
        pen.dot(end, wide * 2.0, s.l.ink("ground"));
        pen.dot(end, wide * 1.4, c);
    }
}
