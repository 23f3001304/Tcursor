use super::{Move, Picture, Spot};
use crate::objects::find::edge::Mask;

// A point of the thing that is easy to find again.
#[derive(Clone, Copy)]
pub struct Mark {
    x: f32,
    y: f32,
    tone: [i32; 3],
}

const TILES: usize = 5;
const IN_TILE: usize = 24;
const FEWEST: usize = 8;
// How far it is looked for around the place where it should be, in points.
pub const FAR: i32 = 32;
pub const NEAR: i32 = 8;
const STEPS: i32 = 8;
// A difference of a point counts no more than this: what stands in front of a thing must not push it away.
const MOST: i32 = 90;

impl Picture<'_> {
    fn at(&self, x: i32, y: i32) -> [i32; 3] {
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let i = (y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize * 3;
        [0, 1, 2].map(|c| self.rgb[i + c] as i32)
    }

    fn clear(&self, x: i32, y: i32) -> i32 {
        let own = self.at(x, y);
        let to = |x, y| {
            let next = self.at(x, y);
            (0..3).map(|c| (next[c] - own[c]).abs()).sum::<i32>()
        };
        to(x + 2, y) + to(x, y + 2)
    }
}

// How badly the marks fit when they have moved like this, as a mean.
pub fn off(marks: &[Mark], to: Picture, m: &Move) -> i32 {
    let one = |k: &Mark| {
        let (x, y) = m.of((k.x, k.y));
        let now = to.at(x.round() as i32, y.round() as i32);
        let all: i32 = (0..3).map(|c| (now[c] - k.tone[c]).abs()).sum();
        all.min(MOST)
    };
    marks.iter().map(one).sum::<i32>() * 16 / marks.len().max(1) as i32
}

// The best place around the one `m` says, first in large steps, then in small ones.
pub fn searched(marks: &[Mark], to: Picture, m: Move, far: i32) -> (i32, Move) {
    let mut best = (off(marks, to, &m), m);
    let coarse = far / STEPS;
    for (step, reach) in [(coarse, STEPS), (1, coarse)] {
        let around = best.1;
        for (x, y) in (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (x, y))) {
            let next = around.on((x * step, y * step));
            let v = off(marks, to, &next);
            if v < best.0 {
                best = (v, next);
            }
        }
    }
    best
}

// Marks of the thing, tile by tile.
pub fn marks(from: Picture, mask: &Mask) -> Vec<(Spot, Vec<Mark>)> {
    let (w, h) = (from.size.0 as i32, from.size.1 as i32);
    let on = |x: i32, y: i32| {
        let of = |v: i32, all: i32, n: usize| (v as usize * n / all as usize).min(n - 1);
        mask.px[of(y, h, mask.h) * mask.w + of(x, w, mask.w)] > 100
    };
    let all: Vec<usize> = (0..mask.px.len()).filter(|i| mask.px[*i] > 100).collect();
    let ends = |of: &dyn Fn(usize) -> usize, n: usize, size: i32| {
        let (a, b) = all
            .iter()
            .fold((n, 0), |(a, b), i| (a.min(of(*i)), b.max(of(*i) + 1)));
        (a as i32 * size / n as i32, b as i32 * size / n as i32)
    };
    let (l, r) = ends(&|i| i % mask.w, mask.w, w);
    let (t, b) = ends(&|i| i / mask.w, mask.h, h);
    let mut tiles = Vec::new();
    for i in 0..(TILES * TILES) as i32 {
        let side = |from: i32, to: i32, n: i32| from + (to - from) * n / TILES as i32;
        let (x0, x1) = (
            side(l, r, i % TILES as i32),
            side(l, r, i % TILES as i32 + 1),
        );
        let (y0, y1) = (
            side(t, b, i / TILES as i32),
            side(t, b, i / TILES as i32 + 1),
        );
        let step = (((x1 - x0) * (y1 - y0)) as f32 / 900.0).sqrt().max(1.0) as usize;
        let places = (y0..y1).step_by(step);
        let places = places.flat_map(|y| (x0..x1).step_by(step).map(move |x| (x, y)));
        let mut some: Vec<_> = places
            .filter(|(x, y)| on(*x, *y))
            .map(|(x, y)| (from.clear(x, y), x, y))
            .collect();
        some.sort_by_key(|s| std::cmp::Reverse(s.0));
        some.truncate(IN_TILE);
        let own: Vec<Mark> = some
            .iter()
            .map(|(_, x, y)| Mark {
                x: *x as f32,
                y: *y as f32,
                tone: from.at(*x, *y),
            })
            .collect();
        if own.len() >= FEWEST {
            let n = own.len() as f32;
            let middle = own
                .iter()
                .fold((0.0, 0.0), |m, k| (m.0 + k.x / n, m.1 + k.y / n));
            tiles.push((middle, own));
        }
    }
    tiles
}
