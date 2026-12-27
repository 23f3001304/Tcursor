use super::super::kit::{Label, Sheet, GAP};
use super::{halves, list, shares};
use crate::edit::art::shape::read::wedge;
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::{Pen, FILL};
use std::f32::consts::TAU;

const HOLE: f32 = 0.64;
// A gauge is three quarters of a ring.
const OPEN: f32 = 0.75;

pub fn donut(pen: &mut Pen, s: &Sheet) {
    let (at, beside) = halves(s);
    let r = at[2] / 2.0;
    let mid = [at[0] + r, at[1] + r];
    let hole = r * s.plot.thick.map_or(HOLE, |t| t.clamp(0.0, 0.94));
    let all = shares(s);
    let q = s.grown(0, 1);
    let fine = 0.12 / pen.grows().max(1e-3);
    let mut from = 0.0;
    for (i, share) in all.iter().enumerate() {
        let to = from + share;
        // All of it opens like a fan, so no part runs ahead of its neighbour.
        let (a, b) = (from * q * TAU, to * q * TAU);
        let half = if all.len() > 1 {
            (GAP / 2.0 / r).min((b - a) * 0.3)
        } else {
            0.0
        };
        if b - a > 1e-4 {
            pen.shape(
                &wedge(mid, [r, hole], a + half, b - half).flat(fine),
                FILL,
                s.own(i),
            );
        }
        from = to;
    }
    if from < 0.999 {
        let rest = Paint::from(s.l.ink("line"));
        pen.shape(
            &wedge(mid, [r, hole], from * q * TAU, q * TAU).flat(fine),
            FILL,
            rest,
        );
    }
    // In its middle stands the number it is about.
    let about = s
        .rows
        .iter()
        .find(|r| s.is_focus(r))
        .or(s.rows.first().filter(|_| s.rows.len() == 1));
    if let Some(row) = about.filter(|_| hole > s.size * 1.6) {
        let own = Label {
            size: (hole * 0.56).min(s.size * 3.4),
            weight: 800,
            wide: Some(hole * 1.7),
            ..s.label(s.say(row.value * q), mid, Side::Middle)
        };
        s.put(pen, own);
    }
    if let Some(on) = beside.filter(|_| s.rows.len() > 1) {
        list(pen, s, on);
    }
}

// One number on its way to the most there can be.
pub fn gauge(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let row = s.rows[0];
    let most = s.plot.most.unwrap_or(100.0).max(1e-6);
    // The open quarter below leaves some of its square empty.
    let r = (w / 2.0).min(h / 1.72);
    let wide = r * 0.17;
    let mid = [x + w / 2.0, y + r + (h - r * 1.72).max(0.0) / 2.0];
    let q = s.grown(0, 1);
    let much = (row.value / most).clamp(0.0, 1.0) * q;
    pen.apart(|pen| {
        pen.shift(mid[0], mid[1]);
        pen.turn(-OPEN * TAU / 2.0);
        pen.arc([0.0; 2], r - wide / 2.0, OPEN, wide, s.l.ink("line"));
        if much > 0.0 {
            pen.arc([0.0; 2], r - wide / 2.0, OPEN * much, wide, s.tone(row));
        }
    });
    let number = Label {
        size: r * 0.52,
        weight: 800,
        wide: Some(r * 1.4),
        ..s.label(
            s.say(row.value * q),
            [mid[0], mid[1] - r * 0.02],
            Side::Middle,
        )
    };
    s.put(pen, number);
    if s.plot.names && !row.name.is_empty() {
        let own = Label {
            tone: s.quiet,
            alpha: (q * 3.0).min(1.0),
            wide: Some(r * 1.3),
            ..s.label(&row.name, [mid[0], mid[1] + r * 0.48], Side::Middle)
        };
        s.put(pen, own);
    }
}
