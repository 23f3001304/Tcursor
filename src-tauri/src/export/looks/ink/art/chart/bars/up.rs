use super::super::kit::{rungs, step, Label, Sheet, SMALL};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::art::draw::mark;
use crate::export::looks::ink::pen::Pen;

// Columns that stand side by side: names under them, numbers on top.
pub fn up(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let low = s.rows.iter().map(|r| r.value).fold(0.0, f32::min);
    let most = s.most();
    let scale = match s.plot.grid {
        true => s.wide(&s.say(most), s.size * SMALL) + s.size * 0.6,
        false => 0.0,
    };
    let (x, w) = (x + scale, w - scale);
    let slot = w / n as f32;
    // The numbers are large where there is room for them.
    let widest = s.rows.iter().map(|r| s.wide(&s.say(r.value), 1.0));
    let widest = widest.fold(0.0, f32::max).max(1e-3);
    let big = (slot * 0.86 / widest).clamp(s.size * 0.8, s.size * 1.7);
    let longest = s
        .rows
        .iter()
        .map(|r| s.wide(&r.name, s.size))
        .fold(0.0, f32::max);
    // Names that are too long for their column take two lines.
    let two = longest > slot * 0.94;
    let names = match s.names(1.0) > 0.0 {
        true => s.size * if two { 2.9 } else { 1.7 },
        false => 0.0,
    };
    let icons = if s.rows.iter().any(|r| !r.icon.is_empty()) {
        s.size * 1.7
    } else {
        0.0
    };
    let numbers = if s.plot.numbers { big * 1.3 } else { 0.0 };
    let below = if low < 0.0 { numbers } else { 0.0 };
    let ground = y + h - names - icons - below;
    let high = (ground - y - numbers).max(1.0);
    let on = |v: f32| ground - high * (v - low) / (most - low);
    if s.plot.grid {
        let by = step(most - low, 4.0);
        for v in rungs(low, most, by) {
            s.hairline(pen, [x, on(v)], [x + w, on(v)]);
            s.put(
                pen,
                s.small(s.rung(v, by), [x - s.size * 0.5, on(v)], Side::Right),
            );
        }
    }
    let thick = (slot * s.plot.thick.unwrap_or(0.76).clamp(0.05, 1.0)).min(s.size * 7.0);
    for (i, r) in s.rows.iter().enumerate() {
        let (q, mid) = (s.grown(i, n), x + slot * (i as f32 + 0.5));
        let c = s.tone(r);
        let (a, b) = (on(0.0), on(r.value.min(most) * q));
        let seen = (q * 4.0).min(1.0);
        let (l, t) = (mid - thick / 2.0, mid + thick / 2.0);
        match b <= a {
            true => s.bar(pen, [l, b, t, a], 3, c),
            false => s.bar(pen, [l, a, t, b], 1, c),
        }
        if s.plot.numbers {
            let by = if r.value < 0.0 { 0.62 } else { -0.62 };
            let own = Label {
                size: big,
                tone: s.word(r),
                alpha: seen,
                weight: 620,
                ..s.label(s.say(r.value * q), [mid, b + big * by], Side::Middle)
            };
            s.put(pen, own);
        }
        if !r.icon.is_empty() {
            let side = s.size * 1.3;
            let at = [mid - side / 2.0, ground + below + s.size * 0.45, side, side];
            mark(pen, &r.icon, at, side / 12.0, seen, s.word(r).into());
        }
        if names > 0.0 {
            let own = Label {
                size: s.size * 0.88,
                tone: s.word(r),
                alpha: seen,
                wide: Some(slot * 0.96),
                ..s.label(
                    &r.name,
                    [mid, ground + below + icons + names / 2.0 + s.size * 0.1],
                    Side::Middle,
                )
            };
            s.put(pen, own);
        }
    }
    s.ground(pen, [x, on(0.0)], [x + w, on(0.0)]);
    if let Some(m) = s.plot.mark.as_ref().filter(|m| m.value <= most) {
        let at = on(m.value);
        s.mark(
            pen,
            m,
            [[x, at], [x + w, at]],
            [x + w, at - s.size * 0.7],
            Side::Right,
        );
    }
}
