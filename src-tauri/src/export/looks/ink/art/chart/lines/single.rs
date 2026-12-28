use super::super::kit::{Label, Sheet};
use super::super::scale::{ends, left, scale, Field};
use super::{limit, line};
use crate::edit::art::part::chart::Plot;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::draw::line::between;
use crate::export::looks::ink::art::draw::line::long as length;
use crate::export::looks::ink::pen::Pen;

// How large the number at the head of the line is.
const HEAD: f32 = 1.9;

// One line whose periods are the names of the rows. The number goes with its head.
pub fn single(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let values: Vec<f32> = s.rows.iter().map(|r| r.value).collect();
    let ends = ends(s, 1);
    let left = left(s, ends).max(s.size * 0.3);
    let right = match s.plot.numbers {
        true => s.wide(&s.say(values[n - 1]), s.size * HEAD) + s.size,
        false => s.size * 0.6,
    };
    let named = s.plot.names && s.rows.iter().any(|r| !r.name.is_empty());
    let low = if named { s.size * 1.4 } else { s.size * 0.4 };
    let on = [x + left, y + s.size, w - left - right, h - low - s.size];
    let f = Field {
        on: on.map(|v| v.max(1.0)),
        ends,
        columns: n,
    };
    let names = s.rows.iter().map(|r| r.name.clone());
    let plot = Plot {
        columns: names.filter(|_| named).collect(),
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
    line(pen, s, &f, &points, c, true, q);
    if s.plot.numbers {
        let at = q * (n - 1) as f32;
        let (i, part) = ((at as usize).min(n - 1), at.fract());
        let next = values[(i + 1).min(n - 1)];
        let end = between(&points, 0.0, length(&points) * q);
        let end = end.last().copied().unwrap_or(points[0]);
        let own = Label {
            size: s.size * HEAD,
            weight: 620,
            ..s.label(
                s.say(values[i] + (next - values[i]) * part),
                [end[0] + s.size * 0.6, end[1]],
                Side::Left,
            )
        };
        s.put(pen, own);
    }
    // Numbers of the focus stay where the line has passed them.
    for i in (0..n - 1).filter(|i| s.is_focus(s.rows[*i])) {
        let seen = ((q * (n - 1) as f32 - i as f32) * 2.0).clamp(0.0, 1.0);
        let up = i == 0 || values[i] >= values[i - 1];
        let by = s.size * if up { -1.0 } else { 1.0 };
        pen.dot(points[i], s.size * 0.18 * seen, c);
        let own = Label {
            alpha: seen,
            weight: 620,
            ..s.label(
                s.say(values[i]),
                [points[i][0], points[i][1] + by],
                Side::Middle,
            )
        };
        s.put(pen, own);
    }
    limit(pen, s, &f);
}
