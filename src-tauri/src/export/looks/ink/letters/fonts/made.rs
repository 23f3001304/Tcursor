use super::colr::layers;
use super::cut::Cut;
use super::letter::ink;
use super::pictured::PICTURED;
use super::{file, Glyph, EMOJI};
use ab_glyph::GlyphId;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// A letter of a font inside of a larger one: where its baseline starts and how large it is, in ems.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub file: u8,
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub k: f32,
}

impl Part {
    pub fn right(self, x: f32) -> Part {
        Part {
            x: self.x + x,
            ..self
        }
    }

    // The outlines it is made of: an emoji has one for each of its layers.
    pub fn outlines(&self) -> Vec<u16> {
        match self.file as usize {
            EMOJI => layers(self.id).iter().map(|l| l.id).collect(),
            _ => vec![self.id],
        }
    }

    fn ink(&self) -> [f32; 4] {
        let Some(font) = file(self.file as usize) else {
            return NONE;
        };
        let all = self.outlines().into_iter().map(|id| ink(font, GlyphId(id)));
        let [x0, y0, x1, y1] = all.filter(|b| b[2] > b[0]).fold(NONE, both);
        let (x, y, k) = (self.x, self.y, self.k);
        [x + x0 * k, y + y0 * k, x + x1 * k, y + y1 * k]
    }
}

const NONE: [f32; 4] = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];

fn both(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

// In place of a font's number: letters that hang together, and emoji with their colours.
const JOINED: u8 = 254;
const PICTURE: u8 = 255;

type Bits = Vec<[u32; 5]>;

#[derive(Default)]
struct Known {
    all: Vec<(Arc<[Part]>, [f32; 4])>,
    by: HashMap<Bits, u32>,
}

static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

// INVARIANT: what was put together once keeps its number for ever. The numbers of the atlases follow from it.
fn join(parts: &[Part], wide: f32, as_file: u8) -> Glyph {
    let bits = |p: &Part| {
        let from = (p.file as u32) << 16 | p.id as u32;
        let [x, y, k] = [p.x, p.y, p.k].map(f32::to_bits);
        [from, x, y, k, as_file as u32]
    };
    let key: Bits = parts.iter().map(bits).collect();
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let known = known.get_or_insert_default();
    let id = *known.by.entry(key).or_insert_with(|| {
        let ink = parts.iter().map(Part::ink).fold(NONE, both);
        let ink = if ink[2] > ink[0] { ink } else { [0.0; 4] };
        known.all.push((parts.into(), ink));
        known.all.len() as u32 - 1
    });
    Glyph {
        file: as_file,
        id,
        cut: Cut::default(),
        wide,
        ink: known.all[id as usize].1,
    }
}

// Several letters as one, drawn with one outline around all of them.
pub fn joined(parts: &[Part], wide: f32) -> Glyph {
    join(parts, wide, JOINED)
}

pub fn picture(parts: &[Part], wide: f32) -> Glyph {
    join(parts, wide, PICTURE)
}

impl Glyph {
    // Whether it is put together from letters of a font.
    pub fn made(&self) -> bool {
        self.file >= JOINED
    }

    // Whether it has colours of its own.
    pub fn coloured(&self) -> bool {
        self.file == PICTURE || self.file == PICTURED
    }

    pub fn parts(&self) -> Arc<[Part]> {
        if !self.made() {
            let (file, id) = (self.file, self.id as u16);
            let (x, y, k) = (0.0, 0.0, 1.0);
            return [Part { file, id, x, y, k }].into();
        }
        let known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
        let known = known.as_ref().map(|k| &k.all[self.id as usize]);
        known.map(|k| k.0.clone()).unwrap_or_default()
    }
}
