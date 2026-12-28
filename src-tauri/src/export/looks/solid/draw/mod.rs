mod halo;
mod soft;
mod tile;
pub mod view;

use super::light::studio::Studio;
use super::light::surface::Stuff;
use super::place::P3;
use super::scene::{Eye, Scene};
use halo::{border, Halo, CELL};
use rayon::prelude::*;
use tile::{Drawn, Slice, Tile, SIZE};
use view::{Seen, View};

const LARGEST: usize = 8192;

// Everything a tile needs to know.
pub struct Set<'a> {
    pub scene: &'a Scene,
    pub view: View,
    pub seen: Vec<Seen>,
    pub studio: Studio,
    pub stuff: Vec<Stuff>,
    pub size: [usize; 2],
    pub window: Window,
}

// A part of a larger picture: which pixel of that is its first one, and how large all of it is.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub from: [usize; 2],
    pub of: [usize; 2],
}

impl Window {
    // 1 inside the whole picture, down to 0 at its border.
    pub fn border(&self, [x, y]: [usize; 2]) -> f32 {
        border([x + self.from[0], y + self.from[1]], self.of)
    }
}

// A face of a thing.
pub type Id = [u32; 2];

// Which faces touch which tile, those of the nearest things first, so that what lies behind them can be
// left out early.
fn sorted(seen: &[Seen], wide: usize, high: usize) -> Vec<Vec<Id>> {
    let mut lists = vec![Vec::new(); wide * high];
    let s = SIZE as f32;
    let at = |v: f32, most: usize| ((v / s).max(0.0) as usize).min(most - 1);
    let mut order: Vec<usize> = (0..seen.len()).collect();
    order.sort_by(|a, b| seen[*b].nearest.total_cmp(&seen[*a].nearest));
    for (t, one) in order.into_iter().map(|t| (t, &seen[t])) {
        for (i, f) in one.faces.iter().enumerate() {
            // A tile also looks at the pixels just after its own.
            let [x0, y0, x1, y1] = f.room;
            for y in at(y0 - 2.0, high)..=at(y1 + 1.0, high) {
                for x in at(x0 - 2.0, wide)..=at(x1 + 1.0, wide) {
                    lists[y * wide + x].push([t as u32, i as u32]);
                }
            }
        }
    }
    lists
}

// What was drawn of a slice of the scene: its pixels, how deep the nearest thing in each of them is, when it is not
// all of the scene, and the light that shines out of it, by tiles.
#[derive(Default)]
pub struct Layer {
    pub pixels: Vec<u8>,
    pub deep: Vec<f32>,
    pub shine: Vec<(usize, Vec<P3>)>,
}

fn layer(set: &Set, lists: &[Vec<Id>], slice: Slice) -> Layer {
    let [w, h] = set.size;
    let wide = w.div_ceil(SIZE);
    let near = |id: &&Id| {
        let f = &set.seen[id[0] as usize].faces[id[1] as usize];
        slice.meets([f.depths[0] - f.bulge, f.depths[1] + f.bulge])
    };
    let all = slice == Slice::default();
    let mut tiles: Vec<Drawn> = lists
        .par_iter()
        .enumerate()
        .map_init(Tile::default, |t, (i, list)| {
            let at = [i % wide, i / wide];
            match all {
                true => t.drawn(set, list, at, slice),
                false => {
                    let own: Vec<Id> = list.iter().filter(near).copied().collect();
                    t.drawn(set, &own, at, slice)
                }
            }
        })
        .collect();
    let full = |t: &&Drawn| !t.pixels.is_empty();
    let mut pixels = vec![0u8; w * h * 4];
    pixels
        .par_chunks_mut(w * 4 * SIZE)
        .zip(tiles.par_chunks(wide))
        .for_each(|(out, tiles)| {
            for (i, row) in out.chunks_exact_mut(w * 4).enumerate() {
                let own = row.chunks_mut(SIZE * 4).zip(tiles);
                for (to, t) in own.filter(|(_, t)| full(t)) {
                    let from = t.pixels[i * SIZE..][..SIZE].as_flattened();
                    to.copy_from_slice(&from[..to.len()]);
                }
            }
        });
    let mut deep = vec![];
    if !all {
        deep = vec![f32::NEG_INFINITY; w * h];
        for (n, t) in tiles.iter().enumerate().filter(|(_, t)| full(t)) {
            let (x, y) = (n % wide * SIZE, n / wide * SIZE);
            for (i, row) in t.deep.chunks_exact(SIZE).enumerate().take(h - y) {
                let n = SIZE.min(w - x);
                deep[(y + i) * w + x..][..n].copy_from_slice(&row[..n]);
            }
        }
    }
    let shine = tiles.iter_mut().enumerate();
    let shine = shine.filter(|(_, t)| !t.shine.is_empty());
    Layer {
        pixels,
        deep,
        shine: shine
            .map(|(i, t)| (i, std::mem::take(&mut t.shine)))
            .collect(),
    }
}

// The scene as one picture: red, green, blue and opacity, 8 bit each, with the opacity already in
// the colours.
pub fn picture(scene: &Scene, w: usize, h: usize) -> Vec<u8> {
    let (w, h) = (w.min(LARGEST), h.min(LARGEST));
    let whole = Window {
        from: [0, 0],
        of: [w, h],
    };
    part(scene, w, h, whole)
}

// `w` times `h` pixels of a larger picture.
pub fn part(scene: &Scene, w: usize, h: usize, window: Window) -> Vec<u8> {
    if w == 0 || h == 0 || scene.things.is_empty() {
        return vec![0; w * h * 4];
    }
    let view = |e: &Eye| View::of(e, window.of[0], window.of[1]).from_pixel(window.from);
    let then = scene.then.as_ref().map(view);
    let view = view(&scene.eye);
    let seen = view::seen(scene, &view, then.as_ref(), [w, h]);
    let studio = Studio::of(scene, &view, &seen);
    let set = Set {
        scene,
        view,
        studio,
        stuff: scene.things.iter().map(|t| Stuff::of(&t.skin)).collect(),
        seen,
        size: [w, h],
        window,
    };
    let (wide, high) = (w.div_ceil(SIZE), h.div_ceil(SIZE));
    let lists = sorted(&set.seen, wide, high);
    let mut out = match &scene.focus {
        Some(f) => soft::picture(&set, &lists, f),
        None => layer(&set, &lists, Slice::default()),
    };
    if !out.shine.is_empty() {
        let (mut halo, n) = (Halo::new(w, h), SIZE / CELL);
        for (i, shine) in &out.shine {
            halo.put(shine, n, [i % wide * n, i / wide * n]);
        }
        halo.over(&mut out.pixels, w, window);
    }
    out.pixels
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
