use super::super::kit::{Label, Sheet, SMALL};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::Pen;

// How large the number of a part is beside its name.
const BIG: f32 = 1.35;

// How much height a part's number and name take together.
pub fn high(s: &Sheet) -> f32 {
    s.size * if s.plot.numbers { 2.3 } else { 1.3 }
}

// How wide the one of row `i` is.
pub fn wide_of(s: &Sheet, i: usize) -> f32 {
    let r = s.rows[i];
    let number = match s.plot.numbers {
        true => s.wide(&s.say(r.value), s.size * BIG),
        false => 0.0,
    };
    s.wide(
        &r.name,
        s.size * if s.plot.numbers { SMALL * 1.1 } else { 0.9 },
    )
    .max(number)
}

// What a part is and how much: its number large, its name under it. `at` is the middle of their height.
pub fn label(pen: &mut Pen, s: &Sheet, i: usize, at: [f32; 2], side: Side, room: f32) {
    let (r, q) = (s.rows[i], s.grown(i, s.rows.len()));
    let alpha = (q * 3.0).min(1.0);
    let name = Label {
        size: s.size * if s.plot.numbers { SMALL * 1.1 } else { 0.9 },
        tone: if s.plot.numbers { s.quiet } else { s.word(r) },
        alpha,
        weight: 520,
        wide: Some(room),
        ..s.label(&r.name, at, side)
    };
    if !s.plot.numbers {
        return s.put(pen, name);
    }
    let number = Label {
        size: s.size * BIG,
        tone: s.word(r),
        alpha,
        weight: 620,
        ..s.label(s.say(r.value * q), [at[0], at[1] - s.size * 0.42], side)
    };
    s.put(pen, number);
    let under = [at[0], at[1] + s.size * 0.62];
    s.put(pen, Label { at: under, ..name });
}
