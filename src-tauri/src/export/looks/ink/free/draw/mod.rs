mod layers;
mod marks;
mod plates;
mod rest;
pub mod space;
pub mod tint;

use super::act::at::*;
use super::act::{Four, Score};
use super::set::flow::Grown;
use super::set::path::stand;
use super::set::{Bit, Set};
use crate::edit::words::ink::Side;
use crate::edit::words::place::Path;
use crate::edit::words::Words;
use crate::export::looks::ink::pen::turn::{after, Turn};
use crate::export::looks::ink::pen::{Clip, Pen};
use layers::Brush;
pub use plates::beside;
use rest::Rest;
use space::{moved, Frame, Solid, STAYS};

const LETTER: usize = 0;
const WORD: usize = 1;
const LINE: usize = 2;
const ALL: usize = 3;
// Half of a letter's height, from the middle of its line, in ems.
pub const TALL: f32 = 0.38;
const TRAILS: usize = 5;
const TRAIL_SECS: f32 = 0.04;
const FAR_OUT: f32 = 0.15;

// A text, or one word of it when they come one by one, in its place on the page.
pub struct Item<'a> {
    pub w: &'a Words,
    pub set: Set,
    pub score: Score<'a>,
    // The seconds since it began, and since the whole text did.
    pub t: f32,
    pub run: f32,
    pub at: [f32; 2],
    // Where the pen stood: the page itself, or the window the text lies on.
    pub base: Turn,
    // How strong the shadow of the letters is. A finish that changes their shape leaves none.
    pub shaded: f32,
}

// Where every letter is at one time, and how it is cut then.
struct Moment {
    bits: Vec<Bit>,
    fours: Vec<Four>,
}

// One letter as it is at this moment.
pub(super) struct Ready {
    pub bit: usize,
    pub on: Bit,
    pub solid: Solid,
    pub turn: Turn,
    pub clip: Option<Clip>,
    pub alpha: f32,
    pub blur: f32,
    pub bold: f32,
    pub dust: f32,
    pub wrong: f32,
    pub there: f32,
    pub tone: [f32; 4],
    // How far in front of its place it is, in its own height.
    pub out: f32,
}

impl Item<'_> {
    fn moment(&self, t: f32) -> Moment {
        let bits = 0..self.set.bits.len();
        let fours: Vec<Four> = bits.map(|i| self.score.at(i, t)).collect();
        if !self.score.recuts && !self.score.rooms {
            let bits = self.set.bits.clone();
            return Moment { bits, fours };
        }
        let sum = |f: &Four, k: usize| f.iter().map(|a| a.0[k]).sum::<f32>();
        let one = |f: &Four| Grown {
            weight: sum(f, WEIGHT),
            width: sum(f, WIDTH),
            room: [LETTER, LINE, ALL].iter().map(|k| f[*k].0[ROOM]).product(),
            word: f[WORD].0[ROOM],
        };
        let by: Vec<Grown> = fours.iter().map(one).collect();
        let face = &self.w.face;
        let bits = self.set.grown(&by, face.side, face.steady || face.block);
        Moment { bits, fours }
    }

    // Where a letter rests, with the space between the letters as it is now.
    fn letter(&self, b: &Bit, i: usize, apart: f32) -> Frame {
        let row = &self.set.rows[b.line].bits;
        let nth = (i - row.start) as f32 - (row.len() as f32 - 1.0) / 2.0;
        let s = stand(
            &self.set,
            &self.w.spot,
            [b.mid[0] + b.aside + apart * b.size * nth, b.mid[1]],
        );
        Frame {
            at: s.at,
            turn: s.turn,
            half: [b.wide / 2.0, b.size * TALL],
        }
    }

    // The text's own place in space, then the text, the line and the word: what a letter hangs on.
    fn hangs(&self, r: &Rest, b: &Bit, four: &Four, push: [f32; 3]) -> [Solid; 4] {
        let s = &self.w.spot;
        let base = STAYS
            .turned(s.turn)
            .flipped(s.lean[0])
            .spun(s.lean[1])
            .moved(push[0], push[1], push[2]);
        let on = |m: &Solid, (f, em): &(Frame, f32), a: &At| moved(m, f, a, *em, false);
        let all = on(&base, &r.all, &four[ALL]);
        let line = on(&all, &r.lines[b.line], &four[LINE]);
        [on(&line, &r.words[b.word], &four[WORD]), line, all, base]
    }

    // Letter `i` at that moment, with the whole text pushed away by so much.
    fn ready(&self, r: &Rest, i: usize, m: &Moment, push: [f32; 3]) -> Option<Ready> {
        let (b, four) = (&m.bits[i], &m.fours[i]);
        let sum = |k: usize| four.iter().map(|a| a.0[k]).sum::<f32>();
        let product = |k: usize| four.iter().map(|a| a.0[k]).product::<f32>();
        let most = |k: usize| four.iter().map(|a| a.0[k]).fold(0.0, f32::max);
        let alpha = product(ALPHA);
        if alpha <= 0.002 {
            return None;
        }
        let f = self.letter(b, i, sum(APART));
        let hangs = self.hangs(r, b, four, push);
        let solid = moved(&hangs[0], &f, &four[LETTER], b.size, true);
        let still = moved(&hangs[3], &f, &REST, b.size, true);
        let see = |s: &Solid| s.seen(self.at, [b.size * 0.6; 2]);
        let slot = (0..4).find(|k| four[*k].0[SLOT] > 1e-3);
        let clip = match slot {
            Some(kind) => {
                let on = see(&moved(&hangs[kind], &f, &REST, b.size, true))?;
                let straight = self.w.spot.path == Path::Straight;
                let wide = if straight {
                    1e4
                } else {
                    b.wide / 2.0 + b.size * 0.4
                };
                let [up, down] = self.set.blocks[b.block].reach(0.0);
                let (up, down) = (up.max(b.size * 0.62), down.max(b.size * 0.53));
                let on = after(&self.base, &on);
                Some(Clip::of(&on, [-wide, -up, wide, down], 0.0))
            }
            None => None,
        };
        let mut tone = [0.0; 4];
        for a in four.iter().rev() {
            let own = a.0[TONE + 3];
            if own > 0.0 {
                let mix = |i: usize| tone[i] * (1.0 - own) + a.0[TONE + i] * own;
                tone = [mix(0), mix(1), mix(2), tone[3].max(own)];
            }
        }
        Some(Ready {
            bit: i,
            on: b.clone(),
            turn: after(&self.base, &see(&solid)?),
            clip,
            alpha,
            blur: sum(BLUR).max(0.0),
            bold: sum(BOLD).clamp(-1.0, 1.0),
            dust: 1.0 - four.iter().map(|a| 1.0 - a.0[DUST]).product::<f32>(),
            wrong: most(WRONG),
            there: product(THERE),
            tone,
            out: (solid.z() - still.z()) / b.size.max(1.0),
            solid,
        })
    }

    pub fn draw(&self, pen: &mut Pen) {
        if self.set.bits.is_empty() {
            return;
        }
        let now = self.moment(self.t);
        let (rest, brush) = (self.rest(&now), Brush::of(self, pen));
        let bits = 0..self.set.bits.len();
        let mut all: Vec<Ready> = bits
            .clone()
            .filter_map(|i| self.ready(&rest, i, &now, [0.0; 3]))
            .collect();
        self.echoes(pen, &rest, &brush);
        self.plates(pen, &rest, &now, &all);
        let marks = self.marks(pen, &rest, &now, &all);
        marks.iter().for_each(|m| m.hold(&mut all));
        let draw = |pen: &mut Pen, front: bool| {
            let own = marks.iter().filter(|m| m.mark.front == front);
            own.for_each(|m| m.draw(pen, self.set.size));
        };
        draw(pen, false);
        if self.w.trail > 0.0 {
            for k in (1..=TRAILS).rev() {
                let t = self.t - k as f32 * TRAIL_SECS;
                let was = self.moment(t);
                let old = bits
                    .clone()
                    .filter_map(|i| self.ready(&rest, i, &was, [0.0; 3]));
                for r in old.filter(|r| t > 0.0 && self.moves(&all, r)) {
                    brush.ghost(pen, &r, 1.0 - k as f32 / (TRAILS + 1) as f32);
                }
            }
        }
        all.sort_by(|a, b| a.out.total_cmp(&b.out).then(a.bit.cmp(&b.bit)));
        let from = all.partition_point(|r| r.out < -FAR_OUT);
        let to = all.partition_point(|r| r.out <= FAR_OUT);
        all[..from].iter().for_each(|r| brush.whole(pen, &[r]));
        brush.whole(pen, &all[from..to].iter().collect::<Vec<_>>());
        all[to..].iter().for_each(|r| brush.whole(pen, &[r]));
        draw(pen, true);
    }

    // How far the numbers that count are, from 0 to 1.
    pub(super) fn counted(&self) -> f32 {
        let from = self.score.come * 0.25;
        let long = (self.score.go - from).clamp(0.05, 1.9);
        1.0 - (1.0 - ((self.t - from) / long).clamp(0.0, 1.0)).powi(3)
    }

    // The farthest copies first, so that nearer ones lie on them.
    fn echoes(&self, pen: &mut Pen, rest: &Rest, brush: &Brush) {
        let (e, em) = (&self.w.echo, self.set.size);
        for k in (1..=e.many).rev() {
            let (far, much) = (k as f32, (1.0 - e.fade).powi(k as i32));
            let then = self.moment(self.t - e.lag * far);
            for way in [1.0, -1.0].into_iter().take(1 + e.both as usize) {
                let push = [e.x, e.y, e.z].map(|v| v * em * far * way);
                let all = 0..self.set.bits.len();
                for r in all.filter_map(|i| self.ready(rest, i, &then, push)) {
                    brush.echo(pen, &r, much, e.hollow);
                }
            }
        }
    }

    // A trail of something that stands still would only make its edges thicker.
    fn moves(&self, now: &[Ready], old: &Ready) -> bool {
        let near = |r: &Ready| {
            let of = |i: usize, k: f32| (r.turn[i] - old.turn[i]).abs() * k;
            let size = self.set.bits[old.bit].size;
            of(4, 1.0) + of(5, 1.0) + (0..4).map(|i| of(i, size)).sum::<f32>() < 1.5
        };
        !now.iter().any(|r| r.bit == old.bit && near(r))
    }

    pub fn back(&self) -> bool {
        self.w.face.side == Side::Right
    }
}
