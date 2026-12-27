use super::super::kit::{Label, Sheet};
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::art::draw::mark;
use crate::export::looks::ink::pen::Pen;

const SEEN: usize = 8;
const BEFORE: f32 = 0.7;
const AFTER: f32 = 1.3;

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
    // INVARIANT: a place is the soft count of those ahead, so two bars change places without a jump, and equal
    // ones never lie on each other: the first of them counts as a hair larger.
    let place = |i: usize| -> f32 {
        let own = values[i] - most * 1e-3 * i as f32;
        let ahead = |j: usize| {
            let other = values[j] - most * 1e-3 * j as f32;
            1.0 / (1.0 + ((own - other) / (most * 0.007)).clamp(-40.0, 40.0).exp())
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
    let thick = slot * s.plot.thick.unwrap_or(0.66).clamp(0.05, 1.0);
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
                s.own(i).into(),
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
                ..s.label(&r.name, [x + icons + names, mid], Side::Right)
            };
            s.put(pen, name);
            let own = Label {
                tone: s.word(r),
                weight: 700,
                ..s.label(s.say(values[i] * q), [end + s.size * 0.4, mid], Side::Left)
            };
            s.put(pen, own);
            pen.alpha = was;
        }
    });
    // The period, large in the free corner under the shorter bars.
    if let Some(name) = s.plot.columns.get(now.round() as usize) {
        let own = Label {
            size: s.size * 3.0,
            tone: s.quiet,
            alpha: q,
            weight: 800,
            ..s.label(name, [x + w, y + h - s.size * 1.4], Side::Right)
        };
        s.put(pen, own);
    }
}
