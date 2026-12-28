use super::super::kit::{Label, Sheet, GAP};
use super::super::scale::apart;
use super::labels::{high, label, wide_of};
use super::shares;
use crate::edit::art::shape::read::wedge;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::{Pen, FILL};
use std::f32::consts::TAU;

const HOLE: f32 = 0.78;
// A gauge is three quarters of a ring, with a fine line for each of so many steps.
const OPEN: f32 = 0.75;
const TICKS: usize = 50;

// The ring, with the name of each part beside it. Without names it has the whole box.
pub fn donut(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let named = s.plot.names && s.rows.len() > 1 && s.rows.iter().any(|r| !r.name.is_empty());
    let mid = [x + w / 2.0, y + h / 2.0];
    let all = shares(s);
    let middles: Vec<f32> = all
        .iter()
        .scan(0.0, |to, share| {
            *to += share;
            Some((*to - share / 2.0) * TAU)
        })
        .collect();
    let mut r = (w.min(h) / 2.0).max(1.0);
    let mut names = beside(s, mid, r, &middles);
    // It is as large as the names on its sides let it be.
    while named && r > w.min(h) * 0.2 && names.iter().any(|n| n.room < n.wide) {
        r *= 0.96;
        names = beside(s, mid, r, &middles);
    }
    let hole = r * s.plot.thick.map_or(HOLE, |t| t.clamp(0.0, 0.94));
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
            let part = wedge(mid, [r, hole], a + half, b - half);
            pen.shape(&part.flat(fine), FILL, s.own(i));
        }
        from = to;
    }
    if from < 0.999 {
        let rest = wedge(mid, [r, hole], from * q * TAU, q * TAU);
        pen.shape(&rest.flat(fine), FILL, Paint::from(s.l.ink("line")));
    }
    // In its middle stands the number it is about.
    let about = s.rows.iter().find(|r| s.is_focus(r));
    let about = about.or(s.rows.first().filter(|_| s.rows.len() == 1));
    if let Some(row) = about.filter(|_| hole > s.size * 1.6) {
        let own = Label {
            size: (hole * 0.72).min(s.size * 6.0),
            weight: 640,
            wide: Some(hole * 1.75),
            ..s.label(s.say(row.value * q), mid, Side::Middle)
        };
        s.put(pen, own);
    }
    for n in names.iter().filter(|_| named) {
        let seen = (s.grown(n.i, s.rows.len()) * 3.0).min(1.0);
        pen.line(&n.way, 1.4, Paint::from(s.quiet).thin(seen * 0.8));
        label(pen, s, n.i, n.at, n.side, n.room.max(s.size));
    }
}

// What stands beside a part: the line that leads to it, where the words begin, and the room they have and need.
struct Beside {
    i: usize,
    way: [P2; 3],
    at: P2,
    side: Side,
    room: f32,
    wide: f32,
}

// The names on both sides of a ring of this size, each as near to its part as the others let it.
fn beside(s: &Sheet, mid: P2, r: f32, middles: &[f32]) -> Vec<Beside> {
    let ([x, y, w, h], lead) = (s.at, s.size * 0.9);
    let mut out = Vec::with_capacity(middles.len());
    for right in [true, false] {
        let on: Vec<usize> = (0..middles.len())
            .filter(|i| (middles[*i].sin() >= 0.0) == right)
            .collect();
        let want = |i: &usize| mid[1] - middles[*i].cos() * (r + lead * 0.5);
        let mut heights: Vec<f32> = on.iter().map(want).collect();
        let half = high(s) / 2.0;
        apart(&mut heights, high(s), y + half, y + h - half);
        let (sign, side) = if right {
            (1.0, Side::Left)
        } else {
            (-1.0, Side::Right)
        };
        for (i, at) in on.into_iter().zip(heights) {
            let (sin, cos) = middles[i].sin_cos();
            let edge = [mid[0] + sin * (r + 6.0), mid[1] - cos * (r + 6.0)];
            // It leaves the ring and then runs level, clear of the ring at the height of the words.
            let near = ((at - mid[1]).abs() - half).clamp(0.0, r);
            let clear = (r * r - near * near).sqrt().max(sin.abs() * r) + lead;
            let far = |by: f32| mid[0] + sign * (clear + lead * by);
            let from = far(0.6);
            out.push(Beside {
                i,
                way: [edge, [far(0.0), at], [far(0.35), at]],
                at: [from, at],
                side,
                room: if right { x + w - from } else { from - x },
                wide: wide_of(s, i),
            });
        }
    }
    out
}

// One number on its way to the most there can be.
pub fn gauge(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let row = s.rows[0];
    let most = s.plot.most.unwrap_or(100.0).max(1e-6);
    // The open quarter below leaves some of its square empty.
    let r = (w / 2.0).min(h / 1.72);
    let wide = r * s.plot.thick.map_or(0.1, |t| (1.0 - t).clamp(0.02, 0.4));
    let mid = [x + w / 2.0, y + r + (h - r * 1.72).max(0.0) / 2.0];
    let q = s.grown(0, 1);
    let much = (row.value / most).clamp(0.0, 1.0) * q;
    let seen = (s.l.grown * 4.0).min(1.0);
    pen.apart(|pen| {
        pen.shift(mid[0], mid[1]);
        pen.turn(-OPEN * TAU / 2.0);
        let fine = 0.12 / pen.grows().max(1e-3);
        let ring = |to: f32| wedge([0.0; 2], [r, r - wide], 0.0, OPEN * TAU * to).flat(fine);
        pen.shape(&ring(1.0), FILL, Paint::from(s.l.ink("line")));
        if much > 1e-4 {
            pen.shape(&ring(much), FILL, Paint::from(s.tone(row)));
        }
        for i in 0..=TICKS {
            let (sin, cos) = (i as f32 / TICKS as f32 * OPEN * TAU).sin_cos();
            let long = if i % 5 == 0 { 0.055 } else { 0.028 };
            let [a, b] = [r - wide * 1.35, r - wide * 1.35 - r * long].map(|r| [sin * r, -cos * r]);
            pen.line(&[a, b], 1.6, Paint::from(s.quiet).thin(seen * 0.8));
        }
    });
    let number = Label {
        size: r * 0.58,
        weight: 620,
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
            wide: Some(r * 1.2),
            ..s.label(&row.name, [mid[0], mid[1] + r * 0.46], Side::Middle)
        };
        s.put(pen, own);
    }
}
