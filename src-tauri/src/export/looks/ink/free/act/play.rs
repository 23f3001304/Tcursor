use super::at::*;
use crate::edit::words::motion::{Around, By};
use crate::edit::words::own::{Play, PLAY};
use crate::export::looks::core::formula::{known, Formula};
use crate::export::looks::ink::free::set::Set;
use crate::export::looks::ink::kit::rnd;
use std::sync::Arc;

// Where the pointer is and when and where it last clicked, in letter heights from the middle of the text. The
// click's time is on the clock of the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    pub at: [f32; 2],
    pub click: Option<(f32, [f32; 2])>,
}

impl Default for Hand {
    fn default() -> Self {
        Hand {
            at: [FAR_AWAY; 2],
            click: None,
        }
    }
}

const FAR_AWAY: f32 = 99.0;

// What a formula knows about the part a letter belongs to: its number, how many there are, the same as a
// share, its chance, where it rests, its word and its line.
type Part = [f32; 8];

// One movement of formulas, ready to be worked out.
pub struct Playing {
    by: usize,
    around: Around,
    slot: bool,
    all: Vec<(usize, Arc<Formula>)>,
    parts: Vec<Option<Part>>,
}

impl Playing {
    // `on` says which letters take part, `place` which part each of them belongs to.
    pub fn of(p: &Play, set: &Set, first_word: usize, on: &[bool], place: &[usize]) -> Playing {
        let formulas = p.formulas();
        let made = formulas.iter().enumerate();
        let made = made.filter_map(|(i, (_, f))| known(f, &PLAY).map(|f| (i, f)));
        let mut seen: Vec<(usize, [f32; 2])> = Vec::new();
        for (i, b) in set.bits.iter().enumerate().filter(|(i, _)| on[*i]) {
            let (l, r) = (b.mid[0] - b.wide / 2.0, b.mid[0] + b.wide / 2.0);
            match seen.iter_mut().find(|s| s.0 == place[i]) {
                Some((_, x)) => *x = [x[0].min(l), x[1].max(r)],
                None => seen.push((place[i], [l, r])),
            }
        }
        let n = seen.len();
        let part = |(i, b): (usize, &crate::export::looks::ink::free::set::Bit)| {
            let nth = seen
                .iter()
                .position(|s| s.0 == place[i])
                .filter(|_| on[i])?;
            let (x, y) = match p.by {
                By::All => (0.0, 0.0),
                _ => ((seen[nth].1[0] + seen[nth].1[1]) / 2.0, b.mid[1]),
            };
            Some([
                nth as f32,
                n as f32,
                nth as f32 / (n.max(2) - 1) as f32,
                rnd(place[i] + 1, 6.1),
                x / set.size,
                y / set.size,
                (b.word + first_word) as f32,
                b.line as f32,
            ])
        };
        Playing {
            by: p.by as usize,
            around: p.around,
            slot: p.slot,
            all: made.collect(),
            parts: set.bits.iter().enumerate().map(part).collect(),
        }
    }

    // Moves what letter `i` belongs to, `t` seconds after the text began.
    pub fn onto(&self, out: &mut [At], i: usize, t: f32, len: f32, hand: &Hand) {
        let Some(p) = self.parts[i] else { return };
        let [i, n, k, r, x, y, word, line] = p;
        let from_here = |at: [f32; 2]| [at[0] - x, at[1] - y];
        let [mx, my] = from_here(hand.at);
        let (click, at) = match hand.click {
            Some((then, at)) if t >= then => (t - then, at),
            _ => (FAR_AWAY, [FAR_AWAY; 2]),
        };
        let [cx, cy] = from_here(at);
        let names = [
            t,
            len - t,
            len,
            i,
            n,
            k,
            r,
            x,
            y,
            word,
            line,
            mx,
            my,
            click,
            cx,
            cy,
        ];
        let a = &mut out[self.by].0;
        if self.around != Around::Middle && a[PIVOT..PIVOT + 2] == [0.0; 2] {
            a[PIVOT..PIVOT + 2].copy_from_slice(&pivot(self.around));
        }
        for (key, f) in &self.all {
            let v = f.eval(&names);
            match *key {
                X..=APART => a[*key] += v,
                SIZE..=TALL => a[*key] *= v.max(0.0),
                ALPHA => a[ALPHA] *= v.clamp(0.0, 1.0),
                DUST => a[DUST] = 1.0 - (1.0 - a[DUST]) * (1.0 - v.clamp(0.0, 1.0)),
                WRONG => a[WRONG] = a[WRONG].max(v.clamp(0.0, 1.0)),
                BLUR => a[BLUR] += v.clamp(0.0, 4.0),
                WEIGHT | WIDTH => a[*key] += v,
                _ => a[*key] += v.clamp(-1.0, 1.0),
            }
            match *key {
                ALPHA | SIZE => a[THERE] *= v.clamp(0.0, 1.0),
                DUST => a[THERE] *= 1.0 - v.clamp(0.0, 1.0),
                _ => {}
            }
        }
        if self.slot {
            a[SLOT] = 1.0;
        }
    }
}
