use super::super::kit::{rungs, step, Label, Sheet};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::art::draw::mark;
use crate::export::looks::ink::pen::Pen;

// Bars that have the whole width for themselves: each lies under its name, with its number large at its end.
pub fn over(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let foot = if s.plot.grid { s.size * 1.2 } else { 0.0 };
    let slot = (h - foot) / n as f32;
    let head = s.size * 1.2;
    let much = s.plot.thick.unwrap_or(0.72).clamp(0.05, 1.0);
    let thick = ((slot - head) * much).min(s.size * 2.8);
    let big = (thick * 0.86).clamp(s.size, s.size * 1.9);
    let most = s.most();
    let widest = |r: &&crate::edit::art::row::Row| s.wide(&s.say(r.value), big);
    let numbers = match s.plot.numbers {
        true => s.rows.iter().map(widest).fold(0.0, f32::max) + big * 0.4,
        false => 0.0,
    };
    let long = (w - numbers).max(1.0);
    let on = |v: f32| x + long * (v / most).clamp(0.0, 1.0);
    let low = y + h - foot;
    if s.plot.grid {
        let by = step(most, 4.0);
        for v in rungs(0.0, most, by) {
            s.hairline(pen, [on(v), y + head], [on(v), low]);
            let side = if v > 0.0 { Side::Middle } else { Side::Left };
            s.put(
                pen,
                s.small(s.rung(v, by), [on(v), low + s.size * 0.7], side),
            );
        }
    }
    for (i, r) in s.rows.iter().enumerate() {
        let (q, top) = (s.grown(i, n), y + slot * i as f32);
        let (from, end) = (top + head, on(r.value * q));
        let seen = (q * 4.0).min(1.0);
        s.hairline(pen, [x, from + thick], [x + w, from + thick]);
        s.bar(pen, [x, from, end, from + thick], 0, s.tone(r));
        let mut left = x;
        if !r.icon.is_empty() {
            let side = s.size * 0.9;
            let at = [x, top + head * 0.46 - side / 2.0, side, side];
            mark(pen, &r.icon, at, side / 12.0, seen, s.word(r).into());
            left += side * 1.4;
        }
        let name = Label {
            size: s.size * 0.88,
            tone: s.word(r),
            alpha: seen,
            wide: Some(w + x - left),
            ..s.label(&r.name, [left, top + head * 0.46], Side::Left)
        };
        s.put(pen, name);
        if s.plot.numbers {
            let own = Label {
                size: big,
                tone: s.word(r),
                alpha: seen,
                weight: 620,
                ..s.label(
                    s.say(r.value * q),
                    [end + big * 0.28, from + thick / 2.0],
                    Side::Left,
                )
            };
            s.put(pen, own);
        }
    }
    if let Some(m) = s.plot.mark.as_ref().filter(|m| m.value <= most) {
        let at = on(m.value);
        let line = [[at, y + head * 0.9], [at, low]];
        s.mark(pen, m, line, [at, y + head * 0.4], Side::Middle);
    }
}
