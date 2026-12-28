pub mod draw;
pub mod hole;
pub mod spot;

use super::letters::fonts::cut::CUT_BITS;
use super::letters::fonts::Glyph;
use super::pen::Atlas;
use draw::draw;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// How finely a letter is kept: texels in one em, and how far around its edge distances are known.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub em: f32,
    pub reach: f32,
}

pub const GRAINS: [Grain; 6] = [
    Grain {
        em: 40.0,
        reach: 8.0,
    },
    Grain {
        em: 72.0,
        reach: 12.0,
    },
    Grain {
        em: 128.0,
        reach: 20.0,
    },
    Grain {
        em: 256.0,
        reach: 12.0,
    },
    Grain {
        em: 448.0,
        reach: 12.0,
    },
    // For a letter larger than the picture. A distance has 256 steps, so with a long reach its round edges would
    // show corners.
    Grain {
        em: 900.0,
        reach: 3.0,
    },
];

// Letters up to this many pixels are kept in a grain that knows enough around them for a rim.
pub const RIMMED: f32 = 900.0;
// The finest grain of a picture.
const PICTURE: usize = 4;

pub const WIDE: u32 = 2048;
pub const HIGH: u32 = 8192;
const KEPT: usize = 96 << 20;

// The grain for letters of this many pixels.
pub fn grain(px: f32) -> u8 {
    match px {
        p if p <= 48.0 => 0,
        p if p <= 90.0 => 1,
        p if p <= 210.0 => 2,
        p if p <= 420.0 => 3,
        p if p <= RIMMED => 4,
        _ => 5,
    }
}

// The grain for pictures of this many pixels: they are drawn smaller than they are kept, never larger.
pub fn picture_grain(px: f32) -> u8 {
    let fine = GRAINS.iter().position(|g| g.em >= px * 1.1);
    fine.map_or(PICTURE, |g| g.min(PICTURE)) as u8
}

// One letter at one grain: its distance field, or the picture of an emoji.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub glyph: Glyph,
    pub grain: u8,
    pub picture: bool,
}

pub type Key = u64;

impl Cell {
    pub fn key(&self) -> Key {
        let (id, file) = (self.glyph.id as u64, self.glyph.file as u64);
        let own = id << 12 | (self.picture as u64) << 11 | file << 3 | self.grain as u64;
        match self.glyph.cut.plain() {
            true => own,
            // A font has no more than 65536 letters, so its cut finds room above them.
            false => 1 << 63 | (self.glyph.cut.0 as u64) << (63 - CUT_BITS) | own,
        }
    }

    pub fn reach(&self) -> f32 {
        if self.picture {
            0.0
        } else {
            GRAINS[self.grain as usize].reach
        }
    }

    // The part of the plane it covers, in texels from the start of the baseline: x, y, width, height.
    pub fn frame(&self) -> [i32; 4] {
        let (em, reach) = (GRAINS[self.grain as usize].em, self.reach());
        let [x0, y0, x1, y1] = self.glyph.ink.map(|v| v * em);
        let (x, y) = ((x0 - reach).floor() - 1.0, (y0 - reach).floor() - 1.0);
        let (w, h) = ((x1 + reach).ceil() + 1.0 - x, (y1 + reach).ceil() + 1.0 - y);
        [x, y, w, h].map(|v| v as i32)
    }
}

// Where a letter lies in the atlas (texels), which box around its baseline that is, and how far around
// its edge distances are known (both in ems).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub on: [f32; 4],
    pub frame: [f32; 4],
    pub reach: f32,
}

pub struct Sheet {
    pub atlas: Arc<Atlas>,
    pub at: HashMap<Key, Place>,
}

// INVARIANT: the number follows from the letters alone, so one set of letters has one number for ever,
// also after its atlas was forgotten and made again.
fn number(keys: &[Key]) -> u32 {
    let mut h = 0x811c_9dc5u32;
    for b in keys.iter().flat_map(|k| k.to_le_bytes()) {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    h.max(1)
}

type Made = (Vec<Key>, Arc<Sheet>);

// The atlas for these letters. It is made once and then kept as long as it is used now and then.
pub fn sheet(cells: &HashMap<Key, Cell>) -> Arc<Sheet> {
    static MADE: Mutex<Vec<Made>> = Mutex::new(Vec::new());
    let mut keys: Vec<Key> = cells.keys().copied().collect();
    keys.sort_unstable();
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = made.iter().position(|(k, _)| *k == keys) {
        let found = made.remove(i);
        let sheet = found.1.clone();
        made.push(found);
        return sheet;
    }
    let all: Vec<Cell> = keys.iter().map(|k| cells[k]).collect();
    let sheet = Arc::new(draw(&all, &keys));
    made.push((keys, sheet.clone()));
    let bytes = |m: &[Made]| m.iter().map(|s| s.1.atlas.bytes()).sum::<usize>();
    while made.len() > 1 && bytes(&made) > KEPT {
        made.remove(0);
    }
    sheet
}

#[cfg(test)]
#[path = "atlas_tests.rs"]
mod tests;
