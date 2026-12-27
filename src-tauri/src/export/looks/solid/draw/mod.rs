mod halo;
mod tile;
pub mod view;

use super::light::studio::Studio;
use super::light::surface::Stuff;
use super::scene::Scene;
use halo::{Halo, CELL};
use rayon::prelude::*;
use tile::{Drawn, Tile, SIZE};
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
}

// A face of a thing.
pub type Id = [u32; 2];

// Which faces touch which tile, in the order of the scene.
fn sorted(seen: &[Seen], wide: usize, high: usize) -> Vec<Vec<Id>> {
    let mut lists = vec![Vec::new(); wide * high];
    let s = SIZE as f32;
    let at = |v: f32, most: usize| ((v / s).max(0.0) as usize).min(most - 1);
    for (t, one) in seen.iter().enumerate() {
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

// The scene as one picture: red, green, blue and opacity, 8 bit each, with the opacity already in
// the colours.
pub fn picture(scene: &Scene, w: usize, h: usize) -> Vec<u8> {
    let (w, h) = (w.min(LARGEST), h.min(LARGEST));
    let mut out = vec![0u8; w * h * 4];
    if w == 0 || h == 0 || scene.things.is_empty() {
        return out;
    }
    let view = View::of(&scene.eye, w, h);
    let seen = view::seen(scene, &view);
    let set = Set {
        scene,
        view,
        studio: Studio::of(scene, &view, &seen),
        stuff: scene.things.iter().map(|t| Stuff::of(&t.skin)).collect(),
        seen,
        size: [w, h],
    };
    let (wide, high) = (w.div_ceil(SIZE), h.div_ceil(SIZE));
    let lists = sorted(&set.seen, wide, high);
    let tiles: Vec<Drawn> = lists
        .par_iter()
        .enumerate()
        .map_init(Tile::default, |t, (i, list)| {
            t.drawn(&set, list, [i % wide, i / wide])
        })
        .collect();
    let mut halo = None;
    for (i, t) in tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.pixels.is_empty())
    {
        let (x0, y0) = (i % wide * SIZE, i / wide * SIZE);
        let n = SIZE.min(w - x0);
        for y in y0..(y0 + SIZE).min(h) {
            let row = &t.pixels[(y - y0) * SIZE..][..n];
            out[(y * w + x0) * 4..][..n * 4].copy_from_slice(row.as_flattened());
        }
        if !t.shine.is_empty() {
            let halo = halo.get_or_insert_with(|| Halo::new(w, h));
            halo.put(&t.shine, SIZE / CELL, [x0 / CELL, y0 / CELL]);
        }
    }
    if let Some(halo) = halo {
        halo.over(&mut out, w, h);
    }
    out
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
