pub mod field;
pub mod outline;
pub mod picture;
pub mod scaled;

use super::{number, Cell, Key, Place, Sheet, GRAINS, HIGH, WIDE};
use crate::export::looks::ink::letters::fonts::pictured::{image_of, PICTURED};
use crate::export::looks::ink::pen::{Atlas, Pictures};
use field::field;
use outline::outline;
use picture::picture;
use rayon::prelude::*;
use scaled::scaled;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// Rows of cells, the tall ones first. `None` when they do not fit.
fn pack(cells: &[Cell]) -> Option<(Vec<[u32; 2]>, u32)> {
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by_key(|&i| (-cells[i].frame()[3], i));
    let mut at = vec![[0; 2]; cells.len()];
    let (mut x, mut y, mut row) = (0u32, 0u32, 0u32);
    for i in order {
        let [_, _, w, h] = cells[i].frame().map(|v| v.max(0) as u32);
        if x + w > WIDE {
            (x, y, row) = (0, y + row, 0);
        }
        if w > WIDE || y + h > HIGH {
            return None;
        }
        at[i] = [x, y];
        x += w;
        row = row.max(h);
    }
    Some((at, y + row))
}

// The cells at the finest grain at which all of them fit, their places and the height they need. The largest ones
// give way first.
fn fitted(mut cells: Vec<Cell>) -> (Vec<Cell>, Vec<[u32; 2]>, u32) {
    // A long joined word may be wider than the atlas. Only its own grain gets coarser then.
    for c in &mut cells {
        while c.grain > 0 && c.frame()[2] > WIDE as i32 {
            c.grain -= 1;
        }
    }
    loop {
        match pack(&cells) {
            Some((at, high)) => return (cells, at, high),
            None if cells.iter().all(|c| c.grain == 0) => {
                cells.truncate(cells.len() / 2);
            }
            None => {
                let most = cells.iter().map(|c| c.grain).max().unwrap_or(0);
                let largest = cells.iter_mut().filter(|c| c.grain == most);
                largest.for_each(|c| c.grain -= 1);
            }
        }
    }
}

// Lays the drawn cells into one picture with `bytes` for every texel.
fn laid(
    drawn: &[Arc<Vec<u8>>],
    cells: &[Cell],
    at: &[[u32; 2]],
    high: u32,
    bytes: usize,
) -> Vec<u8> {
    let wide = WIDE as usize * bytes;
    let mut data = vec![0; wide * high as usize];
    for ((one, c), [x, y]) in drawn.iter().zip(cells).zip(at) {
        let long = c.frame()[2].max(1) as usize * bytes;
        for (row, line) in one.chunks_exact(long).enumerate() {
            let to = (*y as usize + row) * wide + *x as usize * bytes;
            data[to..to + long].copy_from_slice(line);
        }
    }
    data
}

fn cell(c: &Cell) -> Vec<u8> {
    let em = GRAINS[c.grain as usize].em;
    let [x, y, w, h] = c.frame();
    let (from, size) = ([x as f32, y as f32], [w as usize, h as usize]);
    if c.glyph.file == PICTURED {
        let long = [c.glyph.ink[2] * em, c.glyph.ink[3] * em];
        return match image_of(c.glyph.id) {
            Some(image) => scaled(&image, from, long, size),
            None => vec![0; size[0] * size[1] * 4],
        };
    }
    if c.picture {
        return picture(&c.glyph.parts(), em, from, size);
    }
    field(&outline(&c.glyph, em), from, size, c.reach()).data
}

// Cells drawn not long ago. The older half goes when both together get too large.
#[derive(Default)]
struct Kept {
    new: HashMap<Key, Arc<Vec<u8>>>,
    old: HashMap<Key, Arc<Vec<u8>>>,
    bytes: usize,
}

const HALF: usize = 48 << 20;

// The drawn cell, from memory if it was drawn before. Letters whose weight moves need new ones each frame,
// while all others stay.
fn kept(c: &Cell) -> Arc<Vec<u8>> {
    static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
    let all = || KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let key = c.key();
    let known = |k: &Kept| k.new.get(&key).or_else(|| k.old.get(&key)).cloned();
    let found = all().as_ref().and_then(known);
    let one = found.unwrap_or_else(|| Arc::new(cell(c)));
    let mut all = all();
    let k = all.get_or_insert_default();
    if k.new.insert(key, one.clone()).is_none() {
        k.bytes += one.len();
    }
    if k.bytes > HALF {
        (k.old, k.bytes) = (std::mem::take(&mut k.new), 0);
    }
    one
}

fn places(cells: &[Cell], at: &[[u32; 2]]) -> Vec<Place> {
    let one = |(c, [x, y]): (&Cell, &[u32; 2])| {
        let em = GRAINS[c.grain as usize].em;
        let [x0, y0, w, h] = c.frame().map(|v| v as f32);
        let (x, y) = (*x as f32, *y as f32);
        Place {
            on: [x, y, x + w, y + h],
            frame: [x0, y0, x0 + w, y0 + h].map(|v| v / em),
            reach: c.reach() / em,
        }
    };
    cells.iter().zip(at).map(one).collect()
}

pub fn draw(cells: &[Cell], keys: &[Key]) -> Sheet {
    let all = cells.iter().copied().zip(keys.iter().copied());
    let (pictures, letters): (Vec<_>, Vec<_>) = all.partition(|(c, _)| c.picture);
    let mut found = HashMap::with_capacity(keys.len());
    let mut part = |part: Vec<(Cell, Key)>, bytes: usize| {
        let (cells, keys): (Vec<Cell>, Vec<Key>) = part.into_iter().unzip();
        let (cells, at, high) = fitted(cells);
        let drawn: Vec<Arc<Vec<u8>>> = cells.par_iter().map(kept).collect();
        found.extend(keys.into_iter().zip(places(&cells, &at)));
        let high = high.max(1);
        (high, laid(&drawn, &cells, &at, high, bytes))
    };
    let (high, data) = part(letters, 1);
    let pictures = match pictures.is_empty() {
        true => Pictures::default(),
        false => {
            let (high, data) = part(pictures, 4);
            Pictures {
                size: (WIDE, high),
                data,
            }
        }
    };
    Sheet {
        at: found,
        atlas: Arc::new(Atlas {
            id: number(keys),
            size: (WIDE, high),
            data,
            pictures,
        }),
    }
}
