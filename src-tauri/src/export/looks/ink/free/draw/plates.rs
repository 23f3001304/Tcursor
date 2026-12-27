use super::space::{moved, Solid};
use super::tint::tone;
use super::{Item, Moment, Ready, Rest, ALL, LINE, TALL, WORD};
use crate::edit::words::ink::Plate;
use crate::edit::words::place::Path;
use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::ink::free::act::at::*;
use crate::export::looks::ink::free::set::path::stand;
use crate::export::looks::ink::pen::paint::{Paint, Rgb};
use crate::export::looks::ink::pen::turn::after;
use crate::export::looks::ink::pen::Pen;
use std::ops::Range;

// How far a line beside the words stands from them, and how wide it is.
pub fn beside(size: f32, pad: f32) -> [f32; 2] {
    let wide = size * mix(0.04, 0.2, pad.min(1.0));
    [size * 0.12 + wide, wide]
}

// Some letters that share one plate, and what the plate hangs on.
struct Group {
    bits: Range<usize>,
    kind: usize,
}

impl Item<'_> {
    pub(super) fn same(&self, differs: impl Fn(usize, usize) -> bool) -> Vec<Range<usize>> {
        let mut out: Vec<Range<usize>> = Vec::new();
        for i in 0..self.set.bits.len() {
            match out.last_mut() {
                Some(r) if !differs(r.end - 1, i) => r.end = i + 1,
                _ => out.push(i..i + 1),
            }
        }
        out
    }

    fn groups(&self) -> Vec<Group> {
        let bits = &self.set.bits;
        let line = |a: usize, b: usize| bits[a].line != bits[b].line;
        let of = |kind: usize, all: Vec<Range<usize>>| {
            let all = all.into_iter();
            all.map(|bits| Group { bits, kind }).collect::<Vec<_>>()
        };
        match self.w.back.kind {
            Plate::None => Vec::new(),
            Plate::All | Plate::Side => of(ALL, vec![0..bits.len()]),
            Plate::Line => of(LINE, self.same(line)),
            Plate::Word => {
                let word = |a: usize, b: usize| line(a, b) || bits[a].word != bits[b].word;
                of(WORD, self.same(word))
            }
            Plate::Accent | Plate::Under => {
                let any = bits.iter().any(|b| b.accent);
                let own = |a: usize, b: usize| line(a, b) || bits[a].accent != bits[b].accent;
                let mut all = of(LINE, self.same(own));
                all.retain(|g| !any || bits[g.bits.start].accent);
                for g in &mut all {
                    let one = bits[g.bits.start].word == bits[g.bits.end - 1].word;
                    g.kind = if one { WORD } else { LINE };
                }
                all
            }
        }
    }

    // What stands behind the letters. It grows as they come and shrinks as they leave.
    pub(super) fn plates(&self, pen: &mut Pen, rest: &Rest, now: &Moment, ready: &[Ready]) {
        let back = &self.w.back;
        for g in self.groups() {
            let many = g.bits.len() as f32;
            let here = ready.iter().filter(|r| g.bits.contains(&r.bit));
            let there = here.map(|r| r.there).sum::<f32>() / many;
            let Some((on, size)) = self.around(now.bits[g.bits.clone()].iter()) else {
                continue;
            };
            if there <= 0.004 {
                continue;
            }
            let (hang, alpha) = self.hang(rest, now, &g);
            let f = self.frame(on);
            let Some(turn) = moved(&hang, &f, &REST, size, true).seen(self.at, f.half) else {
                continue;
            };
            let e = smooth(there, 0.0, 1.0);
            let c = tone(&Some(back.tone.clone()), [0.0; 3]);
            if back.kind == Plate::Under {
                self.under(pen, &hang, on, size, (e, alpha), c);
                continue;
            }
            pen.apart(|pen| {
                pen.at = after(&self.base, &turn);
                pen.alpha *= alpha * back.alpha * (e * 3.0).min(1.0);
                let [w, h] = f.half;
                if back.kind == Plate::Side {
                    let ([gap, wide], h) = (beside(size, back.pad), h * e);
                    let x = if self.back() {
                        w + gap
                    } else {
                        -w - gap - wide
                    };
                    let round = back.round * wide;
                    return pen.fill([x, -h, x + wide, h], round, Paint::from(c));
                }
                let pad = [back.pad * size, back.pad * size * 0.55];
                let [w, h] = [w + pad[0], h + size * (0.5 - TALL) * 0.5 + pad[1]];
                let (mut x0, mut x1) = (-w, w);
                if matches!(back.kind, Plate::Line | Plate::Accent) {
                    let long = 2.0 * w * e;
                    if self.back() {
                        x0 = w - long;
                    } else {
                        x1 = long - w;
                    }
                } else {
                    let k = mix(0.72, 1.0, e);
                    pen.scale(k, k);
                }
                let round = back.round * h;
                if self.w.ink.shadow > 0.0 && back.kind != Plate::Accent {
                    let k = (size / 90.0).clamp(0.3, 1.4);
                    pen.shade(
                        [x0, -h, x1, h],
                        round,
                        20.0 * k,
                        12.0 * k,
                        0.5 * self.w.ink.shadow,
                    );
                }
                pen.fill([x0, -h, x1, h], round, Paint::from(c));
            });
        }
    }

    // A line below the letters, drawn from one end to the other. It bends with the text.
    fn under(
        &self,
        pen: &mut Pen,
        hang: &Solid,
        on: [f32; 4],
        size: f32,
        (e, alpha): (f32, f32),
        c: Rgb,
    ) {
        let back = &self.w.back;
        let Some(turn) = hang.seen(self.at, [size * 0.6; 2]) else {
            return;
        };
        let thick = size * mix(0.05, 0.13, back.pad.min(1.0));
        let (y, long) = (on[3] + size * 0.1 + thick / 2.0, (on[2] - on[0]) * e);
        let x = if self.back() { on[2] - long } else { on[0] };
        let many = if self.w.spot.path == Path::Straight {
            1
        } else {
            24
        };
        let at = |i: usize| {
            let x = x + long * i as f32 / many as f32;
            stand(&self.set, &self.w.spot, [x, y]).at
        };
        let points: Vec<[f32; 2]> = (0..=many).map(at).collect();
        pen.apart(|pen| {
            pen.at = after(&self.base, &turn);
            pen.alpha *= alpha * back.alpha * (e * 3.0).min(1.0);
            pen.line(&points, thick, Paint::from(c));
        });
    }

    fn hang(&self, rest: &Rest, now: &Moment, g: &Group) -> (Solid, f32) {
        let (b, four) = (&now.bits[g.bits.start], &now.fours[g.bits.start]);
        let hangs = self.hangs(rest, b, four, [0.0; 3]);
        let alpha = |from: usize| four[from..].iter().map(|a| a.0[ALPHA]).product::<f32>();
        (
            hangs[g.kind - 1],
            if g.kind == ALL {
                alpha(ALL)
            } else {
                alpha(LINE)
            },
        )
    }
}
