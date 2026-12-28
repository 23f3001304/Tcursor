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
    let studio = Studio::of(scene, &view, &seen);
    let set = Set {
        scene,
        view,
        studio,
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
    out.par_chunks_mut(w * 4 * SIZE)
        .zip(tiles.par_chunks(wide))
        .for_each(|(out, tiles)| {
            let full = |t: &&Drawn| !t.pixels.is_empty();
            for (i, row) in out.chunks_exact_mut(w * 4).enumerate() {
                let own = row.chunks_mut(SIZE * 4).zip(tiles);
                for (to, t) in own.filter(|(_, t)| full(t)) {
                    let from = t.pixels[i * SIZE..][..SIZE].as_flattened();
                    to.copy_from_slice(&from[..to.len()]);
                }
            }
        });
    let mut halo = None;
    for (i, t) in tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.shine.is_empty())
    {
        let halo = halo.get_or_insert_with(|| Halo::new(w, h));
        let n = SIZE / CELL;
        halo.put(&t.shine, n, [i % wide * n, i / wide * n]);
    }
    if let Some(halo) = halo {
        halo.over(&mut out, w, h);
    }
    out
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
