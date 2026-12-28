// The shape in a picture that the model has not looked at, from the shapes before and after it. Things move little in
// so short a time, so it is enough to find out how each part of them has moved.
mod marks;
mod way;

use crate::objects::find::edge::Mask;
use marks::{marks, off, searched, Mark, FAR, NEAR};
use rayon::prelude::*;
use way::Move;

type Spot = (f32, f32);

#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub rgb: &'a [u8],
    pub size: (usize, usize),
}

// The middle of a mask and how large it is, in points.
fn lies(m: &Mask, size: (usize, usize)) -> Option<(Spot, f32)> {
    let (mut n, mut x, mut y) = (0.0f32, 0.0, 0.0);
    for i in (0..m.px.len()).filter(|i| m.px[*i] > 127) {
        n += 1.0;
        x += (i % m.w) as f32 + 0.5;
        y += (i / m.w) as f32 + 0.5;
    }
    let k = (size.0 as f32 / m.w as f32, size.1 as f32 / m.h as f32);
    (n > 0.0).then(|| ((x / n * k.0, y / n * k.1), (n * k.0 * k.1).sqrt()))
}

// How the thing has moved from one picture to another one. `guess` says where it should be.
fn moved(from: Picture, mask: &Mask, to: Picture, guess: Move) -> Move {
    let tiles = marks(from, mask);
    let few = tiles.iter().flat_map(|(_, m)| m.iter().step_by(3));
    let few: Vec<Mark> = few.copied().collect();
    if few.is_empty() {
        return guess;
    }
    let rests = searched(&few, to, Move::shift(0.0, 0.0), NEAR);
    let goes = searched(&few, to, guess, FAR);
    let whole = if goes.0 < rests.0 { goes.1 } else { rests.1 };
    let pair = |(at, m): &(Spot, Vec<Mark>)| (*at, searched(m, to, whole, NEAR).1.of(*at));
    let pairs: Vec<_> = tiles.par_iter().map(pair).collect();
    let Some(first) = Move::fitted(&pairs) else {
        return whole;
    };
    // Once more without the tiles that went another way.
    let near = |(a, b): &(Spot, Spot)| {
        let (x, y) = first.of(*a);
        (x - b.0).hypot(y - b.1) < 3.0
    };
    let good: Vec<_> = pairs.into_iter().filter(near).collect();
    let m = Move::fitted(&good).unwrap_or(first);
    let all: Vec<Mark> = tiles.into_iter().flat_map(|(_, m)| m).collect();
    if off(&all, to, &m) <= off(&all, to, &whole) {
        m
    } else {
        whole
    }
}

fn warped(mask: &Mask, size: (usize, usize), m: &Move) -> Option<Vec<f32>> {
    let back = m.back()?;
    let (w, h) = (size.0 as f32, size.1 as f32);
    let at = |i: usize| {
        let x = ((i % mask.w) as f32 + 0.5) / mask.w as f32 * w;
        let y = ((i / mask.w) as f32 + 0.5) / mask.h as f32 * h;
        let (x, y) = back.of((x, y));
        mask.at(x / w, y / h)
    };
    Some((0..mask.w * mask.h).into_par_iter().map(at).collect())
}

// One the model has looked at.
#[derive(Clone, Copy)]
pub struct Known<'a> {
    pub pic: Picture<'a>,
    pub mask: &'a Mask,
}

// How far apart the edges of two masks are, as a mean, in fields.
fn apart(a: &[f32], b: &[f32], w: usize) -> f32 {
    let on = |v: &f32| *v > 0.5;
    let differ = a.iter().zip(b).filter(|(a, b)| on(a) != on(b)).count();
    let side = |i: usize, j: usize| (j < a.len() && on(&a[i]) != on(&a[j])) as usize;
    let edge: usize = (0..a.len()).map(|i| side(i, i + 1) + side(i, i + w)).sum();
    differ as f32 / edge.max(1) as f32
}

// The mask for a picture between two others, `part` of the way from the first to the second. The second answer is how
// far apart the edges are that come from the first and from the second, in points.
pub fn between(a: Known, b: Known, to: Picture, part: f32) -> Option<(Mask, f32)> {
    let ((ma, la), (mb, lb)) = (lies(a.mask, to.size)?, lies(b.mask, to.size)?);
    let middle = (ma.0 + (mb.0 - ma.0) * part, ma.1 + (mb.1 - ma.1) * part);
    let large = la * (lb / la).powf(part);
    let one = |from: Known, at: Spot, own: f32| {
        let k = large / own;
        let guess = [k, 0.0, middle.0 - k * at.0, 0.0, k, middle.1 - k * at.1];
        let m = moved(from.pic, from.mask, to, Move(guess));
        warped(from.mask, to.size, &m)
    };
    let (from_a, from_b) = rayon::join(|| one(a, ma, la), || one(b, mb, lb));
    let (from_a, from_b) = (from_a?, from_b?);
    let both = from_a.iter().zip(&from_b);
    let px = both.map(|(a, b)| ((a + (b - a) * part) * 255.0).round() as u8);
    let (w, h) = (a.mask.w, a.mask.h);
    let field = (to.size.0 * to.size.1) as f32 / (w * h) as f32;
    let mask = Mask {
        w,
        h,
        px: px.collect(),
    };
    Some((mask, apart(&from_a, &from_b, w) * field.sqrt()))
}

#[cfg(test)]
#[path = "carry_tests.rs"]
mod tests;
