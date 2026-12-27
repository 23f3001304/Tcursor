use super::at::*;
use crate::edit::words::motion::{Around, By};
use crate::edit::words::own::{Play, PLAY};
use crate::export::looks::core::formula::{known, Formula};
use crate::export::looks::ink::free::draw::space::EYE;
use crate::export::looks::ink::free::set::{Bit, Set};
use crate::export::looks::ink::kit::rnd;
use std::sync::Arc;

// What is around the text, in letter heights from its middle: where the pointer is, when and where it last clicked,
// how large the picture is, and the middle of the window with its size. The click's time is on the clock of the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    pub at: [f32; 2],
    pub click: Option<(f32, [f32; 2])>,
    pub picture: [f32; 2],
    pub window: [f32; 4],
}

impl Default for Hand {
    fn default() -> Self {
        Hand {
            at: [FAR_AWAY; 2],
            click: None,
            picture: [14.0, 8.0],
            window: [0.0, 0.0, 12.0, 7.0],
        }
    }
}

const FAR_AWAY: f32 = 99.0;

impl Hand {
    // The pointer, the last click and the seconds since then, as they are seen from this place at that time.
    pub fn from(&self, [x, y]: [f32; 2], t: f32) -> [f32; 5] {
        let (click, at) = match self.click {
            Some((then, at)) if t >= then => (t - then, at),
            _ => (FAR_AWAY, [FAR_AWAY; 2]),
        };
        let [mx, my] = self.at;
        [mx - x, my - y, click, at[0] - x, at[1] - y]
    }
}

// What a formula knows about the part a letter belongs to: its number, how many there are, the same as a
// share, its chance, where it rests, its word and its line, how wide it is, its number in its word or its line and
// how many are in that.
type Part = [f32; 11];

// One movement of formulas, ready to be worked out.
pub struct Playing {
    by: usize,
    around: Around,
    slot: bool,
    all: Vec<(usize, Arc<Formula>)>,
    parts: Vec<Option<Part>>,
    // How large the whole text is, and how far away the eye.
    whole: [f32; 3],
}

// The number of a letter in its word, or of a word in its line, and how many are in that.
fn within(set: &Set, by: By, i: usize) -> (usize, usize) {
    let b = &set.bits[i];
    let count = |all: &[Bit]| match by {
        By::Letter => all.iter().filter(|c| c.word == b.word).count(),
        _ => {
            let mut words: Vec<usize> = all
                .iter()
                .filter(|c| c.line == b.line)
                .map(|c| c.word)
                .collect();
            words.sort_unstable();
            words.dedup();
            words
                .iter()
                .filter(|w| all.len() == set.bits.len() || **w < b.word)
                .count()
        }
    };
    match by {
        By::Letter | By::Word => (count(&set.bits[..i]), count(&set.bits)),
        _ => (0, 1),
    }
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
        let part = |(i, b): (usize, &Bit)| {
            let nth = seen
                .iter()
                .position(|s| s.0 == place[i])
                .filter(|_| on[i])?;
            let [l, r] = seen[nth].1;
            let (x, y) = match p.by {
                By::All => (0.0, 0.0),
                _ => ((l + r) / 2.0, b.mid[1]),
            };
            let (j, jn) = within(set, p.by, i);
            Some([
                nth as f32,
                n as f32,
                nth as f32 / (n.max(2) - 1) as f32,
                rnd(place[i] + 1, 6.1),
                x / set.size,
                y / set.size,
                (b.word + first_word) as f32,
                b.line as f32,
                (r - l) / set.size,
                j as f32,
                jn as f32,
            ])
        };
        Playing {
            by: p.by as usize,
            around: p.around,
            slot: p.slot,
            all: made.collect(),
            parts: set.bits.iter().enumerate().map(part).collect(),
            whole: [set.wide, set.high, EYE].map(|v| v / set.size.max(1.0)),
        }
    }

    // Moves what letter `i` belongs to, `t` seconds after the text began.
    pub fn onto(&self, out: &mut [At], i: usize, t: f32, len: f32, hand: &Hand) {
        let Some(p) = self.parts[i] else { return };
        let [i, n, k, r, x, y, word, line, pw, j, jn] = p;
        let [mx, my, click, cx, cy] = hand.from([x, y], t);
        let ([aw, ah, eye], [pic_w, pic_h]) = (self.whole, hand.picture);
        let [win_x, win_y, win_w, win_h] = hand.window;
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
            pw,
            j,
            jn,
            aw,
            ah,
            pic_w,
            pic_h,
            win_x,
            win_y,
            win_w,
            win_h,
            eye,
        ];
        let a = &mut out[self.by].0;
        if self.around != Around::Middle && a[PIVOT..PIVOT + 2] == [0.0; 2] {
            a[PIVOT..PIVOT + 2].copy_from_slice(&pivot(self.around));
        }
        for (key, f) in &self.all {
            let v = f.eval(&names);
            match *key {
                X..=APART => a[*key] += v,
                SIZE..=TALL | ROOM => a[*key] *= v.max(0.0),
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
