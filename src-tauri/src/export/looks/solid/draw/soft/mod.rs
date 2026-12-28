mod gather;
mod level;

use super::super::place::by;
use super::super::scene::Focus;
use super::halo::{grain, CELL};
use super::tile::{Slice, SIZE};
use super::view::View;
use super::{layer, Id, Layer, Set};
pub use gather::gathered;
pub use level::Level;
use level::Tone;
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

// How much is still seen of what lies below, by the opacity of both and the spots that they fill. Where a surface goes
// on from one slice to the next, each fills its own spots of a pixel and hides nothing of the other.
fn left(above: (f32, u16), below: (f32, u16)) -> f32 {
    let open = 1.0 - above.0;
    let free = (below.1 & !above.1).count_ones() as f32 / below.1.count_ones().max(1) as f32;
    (open / below.0.max(1e-3)).min(free).max(open)
}

// Squares are close enough to how light adds up, and quickly undone.
pub fn light(p: &[u8]) -> [f32; 4] {
    let a = p[3] as f32 / 255.0;
    let k = if a > 0.0 {
        1.0 / (255.0 * 255.0 * a)
    } else {
        0.0
    };
    let one = |v: u8| v as f32 * v as f32 * k;
    [one(p[0]), one(p[1]), one(p[2]), a]
}

fn shown(c: Tone) -> [f32; 4] {
    let a = c[3].clamp(0.0, 1.0);
    let one = |v: f32| (v.max(0.0) * a).sqrt().min(a);
    [one(c[0]), one(c[1]), one(c[2]), a]
}

// The same layer half as large, with how soft it is at each place. The floor has no edge of its own and is as soft as
// what stands around that place: the wall is far away, and what lies before it would get lost in it.
fn small(l: &Layer, all: &[f32], lens: &Lens, [w, h]: [usize; 2]) -> Level {
    let size = [w.div_ceil(2), h.div_ceil(2)];
    let one = |i: usize| {
        let (x, y) = (i % size[0] * 2, i / size[0] * 2);
        let (mut tone, mut soft, mut seen) = ([0.0f32; 5], 0.0, 0.0);
        for i in 0..4 {
            let at = (y + i / 2).min(h - 1) * w + (x + i % 2).min(w - 1);
            let c = light(&l.pixels[at * 4..][..4]);
            (0..4).for_each(|k| tone[k] += c[k] * 0.25);
            tone[4] += all[at] * 0.25;
            if l.fills[at].spots > 0 {
                soft += lens.wide(l.fills[at].deep) * c[3] * 0.125;
                seen += c[3] * 0.25;
            }
        }
        (tone, (if seen > 0.0 { soft / seen } else { 0.0 }, seen))
    };
    let places = 0..size[0] * size[1];
    let (tones, (soft, seen)): (_, (_, Vec<f32>)) = places.into_par_iter().map(one).unzip();
    let mut level = Level { size, tones, soft };
    level.filled(seen);
    level
}

// How opaque the scene is at each place when nothing is soft, by its layers from the furthest on.
fn solid(layers: &[&Layer]) -> Vec<f32> {
    let one = |i: usize| {
        let part = |l: &&Layer| (l.pixels[i * 4 + 3] as f32 / 255.0, l.fills[i].spots);
        let all = layers.iter().map(part).reduce(|below, own| {
            let a = own.0 + below.0 * left(own, below);
            (a, own.1 | below.1)
        });
        all.map_or(0.0, |a| a.0.min(1.0))
    };
    (0..layers[0].fills.len())
        .into_par_iter()
        .map(one)
        .collect()
}

// Where a body goes on in another layer, a soft one ends and fades, and one would see through the body. There the
// picture is made as opaque as it has to be.
fn raise(out: &mut [u8], goals: &[f32]) {
    let all = out.par_chunks_exact_mut(4).zip(goals);
    all.for_each(|(p, goal)| {
        let more = goal * 255.0 / (p[3] as f32).max(1.0);
        if more > 1.0 {
            p.iter_mut()
                .for_each(|v| *v = (*v as f32 * more + 0.5).min(255.0) as u8);
        }
    });
}

// Lays a layer over the picture, soft where it is out of focus. Gives how opaque the picture has to be where the layer
// is: as much as the scene is around that place.
fn over(
    out: &mut [u8],
    l: &Layer,
    all: &[f32],
    lens: &Lens,
    size: [usize; 2],
    back: bool,
) -> Vec<f32> {
    let w = size[0];
    let mut goals = vec![0.0; w * size[1]];
    let wide = gathered(small(l, all, lens, size), back);
    let rows = out.par_chunks_mut(w * 4).zip(goals.par_chunks_mut(w));
    rows.enumerate().for_each(|(y, (row, goals))| {
        for (x, (p, goal)) in row.chunks_exact_mut(4).zip(goals).enumerate() {
            let i = y * w + x;
            let own = &l.pixels[i * 4..][..4];
            let (c, around) = wide.tone(x as f32 / 2.0 - 0.25, y as f32 / 2.0 - 0.25);
            let soft = match l.fills[i].spots {
                0 => around * 2.0,
                _ => lens.wide(l.fills[i].deep),
            };
            // What is only a little soft is a mixture of the sharp and the soft picture.
            let k = ((soft - 0.8) / 1.8).clamp(0.0, 1.0);
            if k <= 0.0 && own[3] == 0 || c[3] <= 0.0 && own[3] == 0 {
                continue;
            }
            if own[3] > 0 {
                *goal = (all[i] * (1.0 - k) + c[4] * k).min(all[i]);
            }
            let c = shown(c);
            let c: [f32; 4] = std::array::from_fn(|n| own[n] as f32 / 255.0 * (1.0 - k) + c[n] * k);
            let g = grain(x, y);
            let rest = 1.0 - c[3];
            for (n, v) in p.iter_mut().enumerate() {
                *v = (c[n] * 255.0 + *v as f32 * rest + g).min(255.0) as u8;
            }
        }
    });
    goals
}

// What shines in a layer lights up the air only as far as nothing nearer hides it.
fn hide(l: &mut Layer, nearer: &[&Layer], [w, h]: [usize; 2]) {
    let (wide, n) = (w.div_ceil(SIZE), SIZE / CELL);
    for (i, cells) in &mut l.shine {
        for (k, light) in cells.iter_mut().enumerate() {
            let [x, y] = [*i % wide * n + k % n, *i / wide * n + k / n].map(|v| v * CELL);
            let rows = y..(y + CELL).min(h);
            let places = rows.flat_map(|y| (x..(x + CELL).min(w)).map(move |x| y * w + x));
            let open = |p: usize| {
                let all = nearer
                    .iter()
                    .map(|o| 1.0 - o.pixels[p * 4 + 3] as f32 / 255.0);
                all.product::<f32>()
            };
            *light = by(*light, places.map(open).sum::<f32>() / (CELL * CELL) as f32);
        }
    }
}

// The scene with everything soft that lies nearer or further than what the eye looks at. What is far away, sharp
// and near are drawn one by one, each without what stands before it, so that nothing of one gets into another.
pub fn picture(set: &Set, lists: &[Vec<Id>], f: &Focus) -> Layer {
    let lens = Lens::of(f, &set.view);
    let (from, to) = (lens.sharp - lens.deep, lens.sharp + lens.deep);
    let whole = Slice::default();
    let mut far = layer(set, lists, Slice { to: from, ..whole });
    let mut mid = layer(set, lists, Slice { from, to });
    let near = layer(set, lists, Slice { from: to, ..whole });
    let mut out = vec![0; far.pixels.len()];
    let all = solid(&[&far, &mid]);
    let goals = over(&mut out, &far, &all, &lens, set.size, true);
    let sharp = out.par_chunks_mut(4).zip(mid.pixels.par_chunks(4));
    sharp.for_each(|(o, m)| {
        let rest = 1.0 - m[3] as f32 / 255.0;
        for (o, m) in o.iter_mut().zip(m) {
            *o = (*m as f32 + *o as f32 * rest + 0.5).min(255.0) as u8;
        }
    });
    raise(&mut out, &goals);
    if near.pixels.par_chunks(4).any(|p| p[3] > 0) {
        let all = solid(&[&far, &mid, &near]);
        let goals = over(&mut out, &near, &all, &lens, set.size, false);
        raise(&mut out, &goals);
    }
    hide(&mut far, &[&mid, &near], set.size);
    hide(&mut mid, &[&near], set.size);
    let shines = [far.shine, mid.shine, near.shine].into_iter().flatten();
    Layer {
        pixels: out,
        shine: shines.collect(),
        fills: vec![],
    }
}
