use super::super::kit::{Label, Sheet};
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::art::draw::mark;
use crate::export::looks::ink::pen::Pen;

const SEEN: usize = 8;
const BEFORE: f32 = 0.7;
const AFTER: f32 = 1.3;
// How many seconds two bars take to change places.
const SWAP: f32 = 0.6;

// How much of the time around `now` the line through these heights is above zero, from 0 to 1. What is nearer counts
// more, so a bar sets off and lands softly.
fn above(d: &[f32], now: f32, half: f32) -> f32 {
    let upto = |at: f32| {
        let q = ((at - now) / half * 0.5 + 0.5).clamp(0.0, 1.0);
        q * q * (3.0 - 2.0 * q)
    };
    let last = d.len().saturating_sub(2);
    let one = |(i, w): (usize, &[f32])| {
        let from = if i == 0 { f32::NEG_INFINITY } else { i as f32 };
        let to = if i == last {
            f32::INFINITY
        } else {
            i as f32 + 1.0
        };
        let turn = i as f32 + w[0] / (w[0] - w[1]);
        match (w[0] > 0.0, w[1] > 0.0) {
            (true, true) => upto(to) - upto(from),
            (true, false) => upto(turn) - upto(from),
            (false, true) => upto(to) - upto(turn),
            _ => 0.0,
        }
    };
    d.windows(2).enumerate().map(one).sum()
}

// Bars that pass one another while time goes by.
pub fn race(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let l = s.l;
    let columns = s.rows.iter().map(|r| r.columns()).max().unwrap_or(1);
    let run = (l.len - BEFORE - AFTER).max(0.5);
    let now = ((l.t - BEFORE) / run).clamp(0.0, 1.0) * (columns - 1) as f32;
    let (i, part) = (now.floor() as usize, now.fract());
    let next = (i + 1).min(columns - 1);
    let values: Vec<f32> = s
        .rows
        .iter()
        .map(|r| mix(r.at(i), r.at(next), part))
        .collect();
    let most = values.iter().copied().fold(1e-6, f32::max);
    let half = SWAP / 2.0 * (columns - 1) as f32 / run;
    // INVARIANT: equal ones never lie on each other: the first of them counts as a hair larger.
    let place = |i: usize| -> f32 {
        let ahead = |j: usize| {
            let hair = if j < i { most * 1e-4 } else { -most * 1e-4 };
            let far = |c: usize| s.rows[j].at(c) - s.rows[i].at(c) + hair;
            above(&(0..columns).map(far).collect::<Vec<_>>(), now, half)
        };
        (0..values.len()).filter(|j| *j != i).map(ahead).sum()
    };
    let shown = s.rows.len().min(SEEN);
    let slot = h / shown as f32;
    let names = s.names(0.32);
    let icons = if s.rows.iter().any(|r| !r.icon.is_empty()) {
        s.size * 1.7
    } else {
        0.0
    };
    let from = x + icons + names + s.size * 0.7;
    let widest = s.say(
        s.rows
            .iter()
            .flat_map(|r| (0..columns).map(|c| r.at(c)))
            .fold(0.0, f32::max),
    );
    let long = (x + w - from - s.wide(&widest, s.size) - s.size * 0.8).max(1.0);
    let thick = slot * s.plot.thick.unwrap_or(0.74).clamp(0.05, 1.0);
    let q = s.grown(0, 1);
    pen.apart(|pen| {
        pen.also([x - 4.0, y - 4.0, x + w + 4.0, y + h + 4.0], 0.0);
        for (i, r) in s.rows.iter().enumerate() {
            let at = place(i);
            if at > shown as f32 + 0.2 {
                continue;
            }
            let seen = (shown as f32 - at).clamp(0.0, 1.0) * (q * 4.0).min(1.0);
            let (mid, end) = (y + slot * (at + 0.5), from + long * values[i] / most * q);
            let was = pen.alpha;
            pen.alpha *= seen;
            s.bar(
                pen,
                [from, mid - thick / 2.0, end, mid + thick / 2.0],
                0,
                s.own(i),
            );
            if !r.icon.is_empty() {
                let side = s.size * 1.2;
                mark(
                    pen,
                    &r.icon,
                    [x, mid - side / 2.0, side, side],
                    side / 12.0,
                    1.0,
                    s.word(r).into(),
                );
            }
            let name = Label {
                tone: s.word(r),
                wide: Some(names + 1.0),
                ..s.label(&r.name, [x + icons, mid], Side::Left)
            };
            s.put(pen, name);
            let own = Label {
                tone: s.word(r),
                weight: 620,
                ..s.label(s.say(values[i] * q), [end + s.size * 0.4, mid], Side::Left)
            };
            s.put(pen, own);
            pen.alpha = was;
        }
    });
    // The period, large in the free corner under the shorter bars.
    if let Some(name) = s.plot.columns.get(now.round() as usize) {
        let own = Label {
            size: (s.size * 4.4).min(w * 0.115),
            tone: s.l.ink("rest"),
            alpha: q,
            weight: 640,
            ..s.label(
                name,
                [x + w, y + h - (s.size * 2.0).min(w * 0.05)],
                Side::Right,
            )
        };
        s.put(pen, own);
    }
}

#[cfg(test)]
#[path = "race_tests.rs"]
mod tests;
