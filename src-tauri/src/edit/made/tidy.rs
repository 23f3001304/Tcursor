use super::parts::{Part, Sheets, MOST_CELLS, MOST_SHEETS};
use super::{Made, MAX_KNOBS, MAX_PASSES, MAX_TONES};
use crate::export::looks::core::opts::rgb;

const LONGEST: f32 = 20.0;
const NAME: usize = 40;
const SAY: usize = 160;
const CHOICES: usize = 8;
// The pictures it looks back at lie on the graphics card, so there is an end to it.
pub const MOST_PAST: f32 = 3.0;

fn within(v: &mut f32, lo: f32, hi: f32) {
    *v = if v.is_finite() { v.clamp(lo, hi) } else { lo };
}

fn cut(s: &mut String, most: usize) {
    if s.chars().count() > most {
        *s = s.chars().take(most).collect();
    }
}

// Sheets with many cells are few, and many sheets have few cells.
fn sheets(s: &mut Sheets) {
    s.many = s.many.clamp(1, MOST_SHEETS);
    s.cells = [s.cells[0].clamp(1, 240), s.cells[1].clamp(1, 120)];
    let all = |s: &Sheets| s.many * s.cells[0] * s.cells[1];
    while all(s) > MOST_CELLS {
        s.cells = s.cells.map(|c| (c * 9 / 10).max(1));
        if s.cells == [1, 1] {
            break;
        }
    }
    within(&mut s.eye, 5.0, 110.0);
}

// Everything in its bounds. Formulas are left as they are: `check` has read them.
pub fn tidy(mut m: Made) -> Made {
    cut(&mut m.name, NAME);
    cut(&mut m.say, SAY);
    m.knobs.truncate(MAX_KNOBS);
    for k in &mut m.knobs {
        cut(&mut k.name, NAME);
        if k.name.trim().is_empty() {
            k.name = k.key.clone();
        }
        k.names.truncate(CHOICES);
        if !k.names.is_empty() {
            (k.from, k.to) = (0.0, (k.names.len() - 1) as f32);
        }
        within(&mut k.from, -1000.0, 1000.0);
        within(&mut k.to, -1000.0, 1000.0);
        if k.to <= k.from {
            k.to = k.from + 1.0;
        }
        let (from, to) = (k.from, k.to);
        within(&mut k.at, from, to);
    }
    m.tones.retain(|t| rgb(t).is_some());
    m.tones.truncate(MAX_TONES);
    within(&mut m.come, 0.0, LONGEST);
    within(&mut m.go, 0.0, LONGEST);
    within(&mut m.fps, 0.0, 60.0);
    within(&mut m.ground, 0.0, 1.0);
    if let Some(word) = &mut m.word {
        word.tidy();
    }
    within(&mut m.past, 0.0, MOST_PAST);
    m.parts.truncate(MAX_PASSES);
    for p in &mut m.parts {
        if let Part::Sheets(s) = p {
            sheets(s);
        }
    }
    m
}
