mod gather;
mod level;

use super::super::scene::Focus;
use super::halo::grain;
use super::tile::Slice;
use super::view::View;
use super::{layer, Id, Layer, Set};
use gather::gathered;
use level::Level;
use rayon::prelude::*;

// How soft a thing gets that is one short side of the picture away from what is sharp, and the most that anything
// gets, as shares of the short side.
const GROWS: f32 = 0.085;
const MOST: f32 = 0.036;

// How far a point spreads over the picture, by how deep it lies there.
struct Lens {
    sharp: f32,
    deep: f32,
    much: f32,
    unit: f32,
}

impl Lens {
    fn of(f: &Focus, v: &View) -> Lens {
        let p = v.place.put(f.at);
        Lens {
            sharp: p[2] / (1.0 - p[2] * v.near).max(0.05),
            deep: f.deep.max(1e-3),
            much: f.much.clamp(0.0, 1.0) * GROWS,
            unit: v.unit,
        }
    }

    // In pixels.
    fn wide(&self, deep: f32) -> f32 {
        let far = ((deep - self.sharp).abs() - self.deep).max(0.0);
        let r = far.min(1e3) * self.much;
        r / (1.0 + r / MOST) * self.unit
    }
}

// A surface goes on from one slice to the next when both show it this close to where they meet.
const MEETS: f32 = 0.03;

// How surely what two slices show in a pixel is one surface.
fn one([a, b]: [f32; 2], border: f32) -> f32 {
    let far = (a - border).abs().max((b - border).abs());
    (2.0 - far / MEETS).clamp(0.0, 1.0)
}

// How much is still seen of what lies below, by the opacity of both. Of one surface each slice fills its own part of
// a pixel and hides nothing of the other.
fn left(above: f32, below: f32, on: f32) -> f32 {
    let hidden = 1.0 - above;
    hidden + ((hidden / below.max(1e-3)).min(1.0) - hidden) * on
}

// Squares are close enough to how light adds up, and quickly undone.
fn light(p: &[u8]) -> [f32; 4] {
    let a = p[3] as f32 / 255.0;
    let k = if a > 0.0 {
        1.0 / (255.0 * 255.0 * a)
    } else {
        0.0
    };
    let one = |v: u8| v as f32 * v as f32 * k;
    [one(p[0]), one(p[1]), one(p[2]), a]
}

fn shown(c: [f32; 4]) -> [f32; 4] {
    let a = c[3].clamp(0.0, 1.0);
    let one = |v: f32| (v.max(0.0) * a).sqrt().min(a);
    [one(c[0]), one(c[1]), one(c[2]), a]
}

// The same layer half as large, with how soft it is at each place.
fn small(l: &Layer, lens: &Lens, [w, h]: [usize; 2]) -> Level {
    let size = [w.div_ceil(2), h.div_ceil(2)];
    let one = |i: usize| {
        let (x, y) = (i % size[0] * 2, i / size[0] * 2);
        let (mut tone, mut soft) = ([0.0f32; 4], 0.0);
        for i in 0..4 {
            let at = (y + i / 2).min(h - 1) * w + (x + i % 2).min(w - 1);
            let c = light(&l.pixels[at * 4..][..4]);
            (0..4).for_each(|k| tone[k] += c[k] * 0.25);
            soft += lens.wide(l.deep[at]) * c[3] * 0.125;
        }
        let a = tone[3];
        (tone, if a > 0.0 { soft / a } else { 0.0 })
    };
    let all = 0..size[0] * size[1];
    let (tones, soft) = all.into_par_iter().map(one).unzip();
    let mut level = Level { size, tones, soft };
    level.filled();
    level
}

// Lays a layer over the picture, soft where it is out of focus.
fn over(
    out: &mut [u8],
    l: &Layer,
    lens: &Lens,
    size: [usize; 2],
    back: bool,
    on: impl Fn(usize) -> f32 + Sync,
) {
    let w = size[0];
    let wide = gathered(small(l, lens, size), back);
    out.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for (x, p) in row.chunks_exact_mut(4).enumerate() {
            let i = y * w + x;
            let own = &l.pixels[i * 4..][..4];
            let (c, around) = wide.tone(x as f32 / 2.0 - 0.25, y as f32 / 2.0 - 0.25);
            let soft = match own[3] {
                0 => around * 2.0,
                _ => lens.wide(l.deep[i]),
            };
            // What is only a little soft is a mixture of the sharp and the soft picture.
            let k = ((soft - 0.8) / 1.8).clamp(0.0, 1.0);
            if k <= 0.0 && own[3] == 0 || c[3] <= 0.0 && own[3] == 0 {
                continue;
            }
            let c = shown(c);
            let c: [f32; 4] = std::array::from_fn(|n| own[n] as f32 / 255.0 * (1.0 - k) + c[n] * k);
            let g = grain(x, y);
            let rest = left(c[3], p[3] as f32 / 255.0, on(i));
            for (n, v) in p.iter_mut().enumerate() {
                *v = (c[n] * 255.0 + *v as f32 * rest + g).min(255.0) as u8;
            }
        }
    });
}

// The scene with everything soft that lies nearer or further than what the eye looks at. What is far away, sharp
// and near are drawn one by one, each without what stands before it, so that nothing of one gets into another.
pub fn picture(set: &Set, lists: &[Vec<Id>], f: &Focus) -> Layer {
    let lens = Lens::of(f, &set.view);
    let (from, to) = (lens.sharp - lens.deep, lens.sharp + lens.deep);
    let whole = Slice::default();
    let far = layer(set, lists, Slice { to: from, ..whole });
    let mid = layer(set, lists, Slice { from, to });
    let near = layer(set, lists, Slice { from: to, ..whole });
    let mut out = vec![0; far.pixels.len()];
    over(&mut out, &far, &lens, set.size, true, |_| 0.0);
    out.par_chunks_mut(4)
        .zip(mid.pixels.par_chunks(4))
        .enumerate()
        .filter(|(_, (_, m))| m[3] > 0)
        .for_each(|(i, (o, m))| {
            let on = one([far.deep[i], mid.deep[i]], from);
            let rest = left(m[3] as f32 / 255.0, o[3] as f32 / 255.0, on);
            for (o, m) in o.iter_mut().zip(m) {
                *o = (*m as f32 + *o as f32 * rest + 0.5).min(255.0) as u8;
            }
        });
    if near.pixels.par_chunks(4).any(|p| p[3] > 0) {
        let on = |i: usize| one([mid.deep[i], near.deep[i]], to);
        over(&mut out, &near, &lens, set.size, false, on);
    }
    let shines = [far.shine, mid.shine, near.shine].into_iter().flatten();
    Layer {
        pixels: out,
        shine: shines.collect(),
        deep: vec![],
    }
}
