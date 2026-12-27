pub mod funnel;
pub mod race;
pub mod stacked;
pub mod up;

use super::kit::{step, Label, Sheet};
use crate::edit::art::part::chart::Chart;
use crate::edit::words::ink::Side;
use crate::export::looks::ink::art::draw::mark;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

const THICK: f32 = 0.56;

// Bars that lie, one under the other: names on the left, numbers at their ends.
pub fn across(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let slot = h / n as f32;
    let icons = if s.rows.iter().any(|r| !r.icon.is_empty()) {
        s.size * 1.7
    } else {
        0.0
    };
    let names = s.names(0.4);
    let air = if names > 0.0 { s.size * 0.7 } else { 0.0 };
    let low = s
        .rows
        .iter()
        .map(|r| r.value)
        .fold(0.0, f32::min)
        .min(s.plot.least.unwrap_or(0.0).min(0.0));
    let most = s.most();
    let numbers = match s.plot.numbers {
        true => {
            s.rows
                .iter()
                .map(|r| s.wide(&s.say(r.value), s.size))
                .fold(0.0, f32::max)
                + s.size * 0.9
        }
        false => 0.0,
    };
    // Numbers below zero stand on the left of their bars.
    let (left, right) = (if low < 0.0 { numbers } else { 0.0 }, numbers);
    let from = x + icons + names + air + left;
    let long = (w - icons - names - air - left - right).max(1.0);
    let on = |v: f32| from + long * (v - low) / (most - low);
    if s.plot.grid {
        let by = step(most - low, 4.0);
        let mut v = (low / by).ceil() * by;
        while v <= most * 1.001 {
            s.hairline(pen, [on(v), y], [on(v), y + h]);
            v += by;
        }
    }
    let dots = s.plot.kind == Chart::Lollipop;
    let thick = (slot * s.plot.thick.unwrap_or(THICK).clamp(0.05, 1.0)).min(s.size * 2.4);
    for (i, r) in s.rows.iter().enumerate() {
        let (q, mid) = (s.grown(i, n), y + slot * (i as f32 + 0.5));
        let c = s.tone(r);
        let v = r.value.min(most) * q;
        let (a, b) = (on(0.0), on(v));
        let seen = (q * 4.0).min(1.0);
        if !r.icon.is_empty() {
            let side = s.size * 1.2;
            let at = [x, mid - side / 2.0, side, side];
            mark(pen, &r.icon, at, side / 12.0, seen, s.word(r).into());
        }
        if names > 0.0 {
            let at = [x + icons + names, mid];
            let own = Label {
                tone: s.word(r),
                alpha: seen,
                wide: Some(names + 1.0),
                ..s.label(&r.name, at, Side::Right)
            };
            s.put(pen, own);
        }
        if dots {
            let r = (thick * 0.36).max(6.0);
            pen.line(
                &[[a, mid], [b, mid]],
                (r * 0.3).max(2.5),
                Paint::from(c).thin(0.55),
            );
            pen.dot([b, mid], r, c);
        } else if b >= a {
            s.bar(
                pen,
                [a, mid - thick / 2.0, b, mid + thick / 2.0],
                0,
                c.into(),
            );
        } else {
            s.bar(
                pen,
                [b, mid - thick / 2.0, a, mid + thick / 2.0],
                2,
                c.into(),
            );
        }
        if s.plot.numbers {
            let air = if dots { (thick * 0.36).max(6.0) } else { 0.0 } + s.size * 0.4;
            let (at, side) = match r.value < 0.0 {
                true => ([b - air, mid], Side::Left),
                false => ([b + air, mid], Side::Left),
            };
            let side = if r.value < 0.0 { Side::Right } else { side };
            let own = Label {
                tone: s.word(r),
                alpha: seen,
                weight: 700,
                ..s.label(s.say(r.value * q), at, side)
            };
            s.put(pen, own);
        }
    }
    s.hairline(pen, [on(0.0), y], [on(0.0), y + h]);
    if let Some(m) = s.plot.mark.as_ref().filter(|m| m.value <= most) {
        let at = on(m.value);
        s.mark(
            pen,
            m,
            [[at, y - s.size * 0.2], [at, y + h]],
            [at, y - s.size * 0.8],
            Side::Middle,
        );
    }
}
