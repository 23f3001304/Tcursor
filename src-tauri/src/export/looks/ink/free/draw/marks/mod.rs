mod shapes;

use super::space::{moved, Solid};
use super::tint::{at, tones};
use super::{Item, Moment, Ready, Rest, ALL, LETTER, LINE, WORD};
use crate::edit::words::marks::{Mark, Shape, MARK};
use crate::edit::words::motion::{By, Part as Of, Who};
use crate::export::looks::core::formula::known;
use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::ink::free::act::{at::*, place, takes};
use crate::export::looks::ink::kit::rnd;
use crate::export::looks::ink::pen::paint::Rgb;
use crate::export::looks::ink::pen::turn::{after, Turn};
use crate::export::looks::ink::pen::{Clip, Pen};
use std::ops::Range;

// One mark where it is right now, with its measures in the units of the page.
pub struct Placed<'a> {
    pub mark: &'a Mark,
    at: Turn,
    size: [f32; 2],
    round: f32,
    rim: f32,
    part: f32,
    alpha: f32,
    tones: [Rgb; 2],
    back: bool,
    bits: Range<usize>,
}

// Letters that share one mark: how many such parts there are, and which one this is.
struct Part {
    bits: Range<usize>,
    nth: usize,
    many: usize,
}

const RIM: f32 = 0.06;

impl Item<'_> {
    // Where no word is marked, what is meant for a marked word is about the last one.
    fn parts(&self, m: &Mark) -> Vec<Part> {
        let (bits, s) = (&self.set.bits, &self.score);
        let last = match m.who {
            Who::Part(Of::Accent) if !bits.iter().any(|b| b.accent) => bits.last().map(|b| b.word),
            _ => None,
        };
        let own = |i: usize| place(&bits[i], m.by, i);
        let differs = |a: usize, b: usize| own(a) != own(b) || bits[a].line != bits[b].line;
        let mut all = match m.by {
            By::All => vec![0..bits.len()],
            _ => self.same(differs),
        };
        all.retain(|r| {
            let any = |i: usize| {
                last == Some(bits[i].word)
                    || takes(&m.who, &bits[i], own(i), s.first_word, &self.set.said)
            };
            r.clone().any(any)
        });
        let many = all.len();
        let one = |(nth, bits)| Part { bits, nth, many };
        all.into_iter().enumerate().map(one).collect()
    }

    // What this part hangs on, and how much of it can be seen by the movement of what it belongs to.
    fn hung(&self, rest: &Rest, now: &Moment, by: By, i: usize) -> (Solid, f32) {
        let (b, four) = (&now.bits[i], &now.fours[i]);
        let hangs = self.hangs(rest, b, four, [0.0; 3]);
        let kind = [LETTER, WORD, LINE, ALL][by as usize];
        let alpha = four[kind..].iter().map(|a| a.0[ALPHA]).product();
        let on = match kind {
            LETTER => {
                let f = self.letter(b, i, 0.0);
                let own = moved(&hangs[0], &f, &four[LETTER], b.size, true);
                // From the letter's own middle back to where the text counts from.
                own.turned(-f.turn.to_degrees())
                    .moved(-f.at[0], -f.at[1], 0.0)
            }
            _ => hangs[kind - 1],
        };
        (on, alpha)
    }

    // Every mark with its place, its measures and its colours, worked out for this moment.
    pub(super) fn marks(
        &self,
        pen: &mut Pen,
        rest: &Rest,
        now: &Moment,
        ready: &[Ready],
    ) -> Vec<Placed<'_>> {
        let marks = &self.w.marks;
        if marks.is_empty() {
            return Vec::new();
        }
        let mut there = vec![0.0; self.set.bits.len()];
        ready.iter().for_each(|r| there[r.bit] = r.there * r.alpha);
        let mut out = Vec::new();
        for m in marks {
            for p in self.parts(m) {
                out.extend(self.placed(pen, rest, now, &there, m, p));
            }
        }
        out
    }

    fn placed<'a>(
        &self,
        pen: &mut Pen,
        rest: &Rest,
        now: &Moment,
        there: &[f32],
        m: &'a Mark,
        p: Part,
    ) -> Option<Placed<'a>> {
        let bits = &now.bits[p.bits.clone()];
        let (on, _) = self.around(bits.iter())?;
        let em = self.set.size.max(1.0);
        let mid = [(on[0] + on[2]) / 2.0, (on[1] + on[3]) / 2.0];
        let first = &bits[0];
        let at_rest = match m.by {
            By::All => [0.0; 2],
            _ => mid.map(|v| v / em),
        };
        let (mut rows, mut tip) = (0.0, [bits[0].mid[0] - bits[0].takes / 2.0, bits[0].mid[1]]);
        let (mut line, mut begun, mut sum) = (first.line, 0.0, 0.0);
        for (b, v) in bits.iter().zip(&there[p.bits.clone()]) {
            if b.line != line {
                (rows, begun, line) = (rows + smooth(begun, 0.0, 2.0), 0.0, b.line);
            }
            (begun, sum) = (begun + v, sum + v);
            if *v > 0.0 {
                let left = b.mid[0] - b.takes / 2.0;
                let from = if tip[1] == b.mid[1] { tip[0] } else { left };
                tip = [mix(from, b.mid[0] + b.takes / 2.0, *v), b.mid[1]];
            }
        }
        rows += smooth(begun, 0.0, 2.0);
        let (many, hand) = (p.many as f32, &self.score.hand);
        let there = sum / bits.len() as f32;
        let [mx, my, click, cx, cy] = hand.from(at_rest, self.t);
        let [pic_w, pic_h] = hand.picture;
        let [win_x, win_y, win_w, win_h] = hand.window;
        let size = [(on[2] - on[0]) / em, (on[3] - on[1]) / em];
        let names: [f32; MARK.len()] = [
            self.t,
            self.score.len - self.t,
            self.score.len,
            p.nth as f32,
            many,
            p.nth as f32 / (many.max(2.0) - 1.0),
            rnd(place(first, m.by, p.bits.start) + 1, 6.1),
            at_rest[0],
            at_rest[1],
            (first.word + self.score.first_word) as f32,
            first.line as f32,
            mx,
            my,
            click,
            cx,
            cy,
            there,
            size[0],
            size[1],
            rows,
            (tip[0] - mid[0]) / em,
            (tip[1] - mid[1]) / em,
            self.counted(),
            self.set.wide / em,
            self.set.high / em,
            pic_w,
            pic_h,
            win_x,
            win_y,
            win_w,
            win_h,
            super::space::EYE / em,
        ];
        let [x, y, wide, high, turn, round, rim, part, alpha, tone] = m
            .formulas()
            .map(|f| known(f.1, &MARK).map(|f| f.eval(&names)));
        let (hang, seen) = self.hung(rest, now, m.by, p.bits.start);
        let alpha = alpha.unwrap_or(seen * (there * 3.0).min(1.0));
        let bent = matches!(m.shape, Shape::Line | Shape::Arrow);
        let high = high.unwrap_or(match m.shape {
            Shape::Hand => 0.9,
            _ if bent => 0.0,
            _ => size[1],
        });
        let size = [wide.unwrap_or(size[0]).max(0.0) * em, high * em];
        let size = [size[0], if bent { size[1] } else { size[1].max(0.0) }];
        let f = self.frame(on);
        let turned = moved(&hang, &f, &REST, em, true).seen(self.at, f.half)?;
        let mut place = turned;
        pen.apart(|pen| {
            pen.at = after(&self.base, &turned);
            pen.shift(x.unwrap_or(0.0) * em, y.unwrap_or(0.0) * em);
            pen.turn(turn.unwrap_or(0.0).to_radians());
            place = pen.at;
        });
        let own = match m.tones.is_empty() {
            true => tones(&self.w.ink.tones),
            false => tones(&m.tones),
        };
        let lines = !matches!(m.shape, Shape::Box | Shape::Ring | Shape::Hand);
        Some(Placed {
            mark: m,
            at: place,
            size,
            round: round.unwrap_or(0.0).max(0.0) * em,
            rim: rim.unwrap_or(if lines { RIM } else { 0.0 }).max(0.0) * em,
            part: part.unwrap_or(1.0).clamp(0.0, 1.0),
            alpha: alpha.clamp(0.0, 1.0),
            tones: [at(&own, tone.unwrap_or(0.0), false), at(&own, 1.0, false)],
            back: self.back(),
            bits: p.bits,
        })
    }
}

impl Placed<'_> {
    // Cuts its letters off at its edge.
    pub fn hold(&self, all: &mut [Ready]) {
        if !self.mark.holds {
            return;
        }
        let [w, h] = self.size.map(|v| v / 2.0);
        let round = match self.mark.shape {
            Shape::Ring => w.min(h),
            _ => self.round.min(w).min(h),
        };
        let clip = Clip::of(&self.at, [-w, -h, w, h], round);
        let own = all.iter_mut().filter(|r| self.bits.contains(&r.bit));
        own.for_each(|r| r.clip = r.clip.or(Some(clip)));
    }

    pub fn draw(&self, pen: &mut Pen, em: f32) {
        if self.alpha <= 0.002 {
            return;
        }
        pen.apart(|pen| {
            pen.at = self.at;
            pen.alpha *= self.alpha;
            self.shape(pen, em);
        });
    }
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
