pub mod count;
pub mod donut;
pub mod strip;

use super::kit::{Label, Sheet};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::Pen;

// What part of the whole every row is. Numbers below zero are no part of anything.
pub fn shares(s: &Sheet) -> Vec<f32> {
    let sum: f32 = s.rows.iter().map(|r| r.value.max(0.0)).sum();
    let all = s.plot.most.unwrap_or(sum).max(sum).max(1e-6);
    s.rows.iter().map(|r| r.value.max(0.0) / all).collect()
}

// The names of the parts with their colours and numbers, one under the other, in the middle of this box.
pub fn list(pen: &mut Pen, s: &Sheet, [x, y, w, h]: [f32; 4]) {
    let n = s.rows.len();
    let line = (h / n as f32).min(s.size * 1.9);
    let top = y + (h - line * n as f32) / 2.0;
    let side = s.size * 0.62;
    for (i, r) in s.rows.iter().enumerate() {
        let mid = top + line * (i as f32 + 0.5);
        let q = s.grown(i, n);
        let was = pen.alpha;
        pen.alpha *= (q * 3.0).min(1.0);
        pen.fill(
            [x, mid - side / 2.0, x + side, mid + side / 2.0],
            side * 0.25,
            s.own(i),
        );
        let text = if s.plot.numbers {
            s.say(r.value * q)
        } else {
            String::new()
        };
        let room = if s.plot.numbers {
            s.wide(&s.say(r.value), s.size) + s.size * 0.5
        } else {
            0.0
        };
        let name = Label {
            tone: s.word(r),
            wide: Some((w - side * 1.6 - room).max(1.0)),
            ..s.label(&r.name, [x + side * 1.6, mid], Side::Left)
        };
        s.put(pen, name);
        let own = Label {
            tone: s.word(r),
            weight: 750,
            ..s.label(&text, [x + w, mid], Side::Right)
        };
        s.put(pen, own);
        pen.alpha = was;
    }
}

// How wide the list wants to be.
pub fn list_wide(s: &Sheet) -> f32 {
    let one = |r: &&crate::edit::art::row::Row| {
        let number = if s.plot.numbers {
            s.wide(&s.say(r.value), s.size) + s.size * 1.2
        } else {
            0.0
        };
        s.wide(&r.name, s.size) + number + s.size
    };
    s.rows.iter().map(one).fold(0.0, f32::max)
}

// A square for the picture and a box for the list: side by side when there is room, else one over the other.
pub fn halves(s: &Sheet) -> ([f32; 4], Option<[f32; 4]>) {
    let [x, y, w, h] = s.at;
    if !s.plot.names || s.rows.iter().all(|r| r.name.is_empty()) {
        let side = w.min(h);
        return (
            [x + (w - side) / 2.0, y + (h - side) / 2.0, side, side],
            None,
        );
    }
    let want = list_wide(s);
    let air = s.size * 1.6;
    if w > h * 1.15 {
        let side = h.min(w * 0.56);
        let list = want.min(w - side - air);
        let left = x + (w - side - air - list) / 2.0;
        return (
            [left, y + (h - side) / 2.0, side, side],
            Some([left + side + air, y, list, h]),
        );
    }
    let high = (s.rows.len() as f32 * s.size * 1.7).min(h * 0.45);
    let side = (h - high - air).min(w);
    let list = want.min(w);
    (
        [x + (w - side) / 2.0, y, side, side],
        Some([x + (w - list) / 2.0, y + side + air, list, high]),
    )
}
