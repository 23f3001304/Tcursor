use super::super::places::Frame;
use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::ink::pen::turn::{after, flat, put, undo, Turn, STILL};
use std::f32::consts::{PI, TAU};

const LEAST: f32 = 1e-3;

// Where a part is on the page: its box in its own units, how these lie on the page, how round its corners are, how
// much of it can be seen, how high a line of its letters is, or 0 when it has none, and how dark its shadow is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub on: Turn,
    pub frame: Frame,
    pub round: f32,
    pub alpha: f32,
    pub tall: f32,
    pub shade: f32,
}

// The same as a box on the page: its middle, its size, its turn, and whatever else it does, such as a lean.
#[derive(Clone, Copy)]
struct Flat {
    mid: [f32; 2],
    size: [f32; 2],
    turn: f32,
    lean: Turn,
}

fn sized([x, y]: [f32; 2]) -> Turn {
    flat([x, 0.0, 0.0, y, 0.0, 0.0])
}

fn moved([x, y]: [f32; 2]) -> Turn {
    flat([1.0, 0.0, 0.0, 1.0, x, y])
}

fn stood(mid: [f32; 2], turn: f32) -> Turn {
    let (s, c) = turn.sin_cos();
    flat([c, s, -s, c, mid[0], mid[1]])
}

impl Flat {
    fn between(&self, to: &Flat, k: f32) -> Flat {
        // The shorter way around.
        let by = (to.turn - self.turn + PI).rem_euclid(TAU) - PI;
        let both = |a: [f32; 2], b: [f32; 2]| [0, 1].map(|i| mix(a[i], b[i], k));
        let mut lean = STILL;
        for (i, v) in lean.iter_mut().enumerate() {
            *v = mix(self.lean[i], to.lean[i], k);
        }
        Flat {
            mid: both(self.mid, to.mid),
            size: both(self.size, to.size),
            turn: self.turn + by * k,
            lean,
        }
    }
}

impl Spot {
    // A part of it, said in shares of its box.
    pub fn part(self, [x, y, w, h]: [f32; 4]) -> Spot {
        let [ax, ay, aw, ah] = self.frame;
        Spot {
            frame: [ax + x * aw, ay + y * ah, w * aw, h * ah],
            round: 0.0,
            ..self
        }
    }

    // A little smaller all around, by so many units of the page.
    pub fn within(self, by: f32) -> Spot {
        let (m, [x, y, w, h]) = (&self.on, self.frame);
        let unit = (m[0] * m[3] - m[1] * m[2]).abs().sqrt().max(LEAST);
        let by = (by / unit).min(w / 2.0).min(h / 2.0);
        Spot {
            frame: [x + by, y + by, w - 2.0 * by, h - 2.0 * by],
            ..self
        }
    }

    fn mid(&self) -> [f32; 2] {
        let [x, y, w, h] = self.frame;
        [x + w / 2.0, y + h / 2.0]
    }

    fn flat(&self) -> Flat {
        let ([cx, cy], [_, _, w, h]) = (self.mid(), self.frame);
        let at = |x: f32, y: f32| put(&self.on, [cx + x * w / 2.0, cy + y * h / 2.0]);
        let (l, r, t, b) = (at(-1.0, 0.0), at(1.0, 0.0), at(0.0, -1.0), at(0.0, 1.0));
        let far = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]).max(LEAST);
        let (mid, size) = (at(0.0, 0.0), [far(l, r), far(t, b)]);
        let turn = (r[1] - l[1]).atan2(r[0] - l[0]);
        let own = after(&self.on, &moved(self.mid()));
        let unit = [w.max(LEAST) / size[0], h.max(LEAST) / size[1]];
        Flat {
            mid,
            size,
            turn,
            lean: after(&after(&undo(&stood(mid, turn)), &own), &sized(unit)),
        }
    }

    // How many units of the page one of its own is.
    fn unit(&self, f: &Flat) -> [f32; 2] {
        [
            f.size[0] / self.frame[2].max(LEAST),
            f.size[1] / self.frame[3].max(LEAST),
        ]
    }

    // How large it looks: by its letters when both have some.
    fn looks(&self, f: &Flat, letters: bool) -> f32 {
        match letters {
            true => self.tall * self.unit(f)[1],
            false => (f.size[0] * f.size[1]).sqrt(),
        }
        .max(LEAST)
    }

    fn rounded(&self, f: &Flat) -> f32 {
        let most = f.size[0].min(f.size[1]) / 2.0;
        (self.round * self.unit(f)[0]).min(most)
    }
}

// Where something that stands at `own` is drawn on the way from `a` to `b`, one of which it is itself. What stretches
// takes the size of the box between the two; everything else keeps its proportions.
pub fn on_way(own: &Spot, (a, b): (&Spot, &Spot), k: f32, stretches: bool) -> Spot {
    let (fa, fb, fo) = (a.flat(), b.flat(), own.flat());
    let now = fa.between(&fb, k);
    let (unit, [cx, cy]) = (own.unit(&fo), own.mid());
    let stand = after(&stood(now.mid, now.turn), &now.lean);
    let on = |unit: [f32; 2]| after(&after(&stand, &sized(unit)), &moved([-cx, -cy]));
    let alpha = mix(a.alpha, b.alpha, k);
    if stretches {
        let [w, h] = [now.size[0] / unit[0], now.size[1] / unit[1]];
        let round = mix(a.rounded(&fa), b.rounded(&fb), k) / unit[0];
        return Spot {
            on: on(unit),
            frame: [cx - w / 2.0, cy - h / 2.0, w, h],
            round,
            alpha,
            ..*own
        };
    }
    let letters = a.tall > 0.0 && b.tall > 0.0;
    let (from, to) = (a.looks(&fa, letters), b.looks(&fb, letters));
    let grows = from * (to / from).powf(k) / own.looks(&fo, letters);
    Spot {
        on: on(unit.map(|u| u * grows)),
        alpha,
        ..*own
    }
}

// How much of the new part and of the old one is there on the way. Two boxes change over without a hole between
// them; of anything else one goes while the other one comes.
pub fn change(both: bool, far: f32) -> [f32; 2] {
    match both {
        true => [1.0, 1.0 - smooth(far, 0.0, 0.6)],
        false => [smooth(far, 0.15, 0.7), 1.0 - smooth(far, 0.1, 0.6)],
    }
}

#[cfg(test)]
#[path = "spot_tests.rs"]
mod tests;
