use crate::edit::made::names::{EVERY, WORD};
use crate::edit::made::{Made, Word};
use crate::edit::words::ink::Face;
use crate::export::looks::ink::atlas::hole::hole;
use crate::export::looks::ink::atlas::spot::widest;
use crate::export::looks::ink::free::set::style;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::Text;
use crate::export::looks::ink::pen::paint::hex;
use crate::export::looks::ink::pen::turn::STILL;
use crate::export::looks::ink::pen::write::Emoji;
use crate::export::looks::ink::pen::{Ink, Page, Pen, FILL};
use crate::export::looks::plan::numbers::{row, U};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex};

// The rows of how the sheet is divided, of the hole, of the widest place, and of the box of each letter.
// `letters.wgsl` reads them.
const FIELDS: usize = 19;
const HOLE: usize = 20;
const STEM: usize = 21;
// The two rows in front of them belong to `time/memory.rs`.
const BOXES: usize = 24;
const MOST: usize = 40 - BOXES;
// The space around a letter in its field, in pixels, so that smaller copies do not see the next one.
const APART: f32 = 5.0;
// How much of the picture the word fills when it just stands there, across and down.
const FILLS: [f32; 2] = [0.9, 0.8];
// Large enough for the finest letters there are, in units of the page.
const SIZE: f32 = 1200.0;
const KEPT: usize = 12;

type Box4 = [f32; 4];

// The word of an effect, set. Each letter has a field of its own on a sheet as large as the picture and is
// stretched over it, so that a formula can take any of them at any size.
pub struct Laid {
    block: Block,
    // The letters with the boxes of their ink, from the middle of the block.
    letters: Vec<(Range<usize>, Box4)>,
    fields: [usize; 2],
    // The same boxes when the word lies in the middle of the picture, in picture heights.
    boxes: Vec<Box4>,
    // Their middles and half their sizes. A hole that is a dot is `full`.
    hole: Box4,
    full: bool,
    stem: Box4,
}

fn both(a: Box4, b: Box4) -> Box4 {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

fn lay(word: &Word, out: [f32; 2]) -> Laid {
    let face = Face {
        font: word.font.clone(),
        weight: word.weight,
        ..Face::default()
    };
    let room = Room {
        wide: 1e6,
        high: 1e6,
        rows: 1,
    };
    let text = Text::new(style(&face), &word.text);
    let block = Block::fit(text, SIZE, room, Align::Middle);
    let base = block.text.style.face().drop * block.size;
    let (mut letters, mut holes, mut wide) = (Vec::new(), Vec::new(), Vec::new());
    for on in block.units() {
        let mut all: Option<Box4> = None;
        for s in on.clone().map(|i| &block.spots[i]) {
            for sign in &block.text.signs[block.text.letters[s.letter].signs.clone()] {
                let (g, at) = (sign.glyph, [s.x + sign.x * block.size, s.y + base]);
                if g.empty() {
                    continue;
                }
                let put = |b: Box4| [0, 1, 2, 3].map(|i| at[i % 2] + b[i] * block.size);
                let ink = put(g.ink);
                all = Some(all.map_or(ink, |a| both(a, ink)));
                holes.extend(hole(&g).map(|h| (h.room, put(h.at), h.ink)));
                let round = |[x, y, r]: [f32; 3]| (r, put([x - r, y - r, x + r, y + r]), true);
                wide.extend(widest(&g).map(round));
            }
        }
        letters.extend(all.map(|b| (on, b)));
    }
    letters.truncate(MOST);
    let all = letters.iter().map(|l| l.1).reduce(both);
    let all = all.unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let mid = [(all[0] + all[2]) / 2.0, (all[1] + all[3]) / 2.0];
    let across = out[0] / out[1];
    let z = (FILLS[0] * across / (all[2] - all[0])).min(FILLS[1] / (all[3] - all[1]));
    let to = |b: Box4| [0, 1, 2, 3].map(|i| (b[i] - mid[i % 2]) * z);
    let largest = |all: Vec<(f32, Box4, bool)>| all.into_iter().max_by(|a, b| a.0.total_cmp(&b.0));
    let stem = largest(wide).unwrap_or_default();
    let (_, hole, full) = largest(holes).unwrap_or(stem);
    let half = |b: Box4| {
        let [x0, y0, x1, y1] = to(b);
        let mid = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        [mid[0], mid[1], (x1 - x0) / 2.0, (y1 - y0) / 2.0]
    };
    // Fields about as wide as letters are.
    let across = (letters.len() as f32 * across / 0.7).sqrt().ceil() as usize;
    let across = across.clamp(1, letters.len().max(1));
    Laid {
        fields: [across, letters.len().div_ceil(across).max(1)],
        boxes: letters.iter().map(|l| to(l.1)).collect(),
        hole: half(hole),
        full,
        stem: half(stem.1),
        letters,
        block,
    }
}

// The word an effect has, set once for a size of the picture and then remembered.
pub fn laid(m: &Made, out: [f32; 2]) -> Option<Arc<Laid>> {
    type Known = HashMap<(Word, [u32; 2]), Arc<Laid>>;
    static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
    let word = m.word.as_ref()?;
    let key = (word.clone(), out.map(|v| v as u32));
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let known = known.get_or_insert_with(HashMap::new);
    if known.len() >= KEPT && !known.contains_key(&key) {
        known.clear();
    }
    let own = || Arc::new(lay(word, out));
    Some(known.entry(key).or_insert_with(own).clone())
}

impl Laid {
    pub fn sheet(&self, page: Page) -> Ink {
        let mut pen = Pen::new(page);
        pen.emoji = Emoji::Shape;
        let (field, apart) = (
            [0, 1].map(|i| page.size[i] / self.fields[i] as f32),
            APART / page.k,
        );
        for (nth, (on, [x0, y0, x1, y1])) in self.letters.iter().enumerate() {
            let at = [nth % self.fields[0], nth / self.fields[0]];
            let at = [0, 1].map(|i| at[i] as f32 * field[i] + apart);
            pen.at = STILL;
            pen.shift(at[0], at[1]);
            pen.scale(
                (field[0] - 2.0 * apart) / (x1 - x0),
                (field[1] - 2.0 * apart) / (y1 - y0),
            );
            pen.some(&self.block, on.clone(), -x0, -y0, FILL, hex(0xffffff));
        }
        pen.done()
    }

    // The chosen area of the effect is the box of its word. `all` holds the values of `EVERY`.
    pub fn about(&self, all: &mut [f32]) {
        let on = self.boxes.iter().copied().reduce(both);
        let on = on.unwrap_or_default();
        let at = |name: &str| EVERY.iter().position(|n| *n == name).expect("a name");
        for (name, v) in ["ax", "ay", "aw", "ah"].into_iter().zip([
            (on[0] + on[2]) / 2.0,
            (on[1] + on[3]) / 2.0,
            on[2] - on[0],
            on[3] - on[1],
        ]) {
            all[at(name)] = v;
        }
    }

    // What the names of `WORD` stand for, and everything the shader needs to find a letter.
    pub fn tell(&self, u: &mut U) -> [f32; WORD.len()] {
        let many = self.boxes.len() as f32;
        let [across, down] = self.fields.map(|v| v as f32);
        u.0[row::PTS + HOLE] = self.hole;
        u.0[row::PTS + STEM] = self.stem;
        u.0[row::PTS + FIELDS] = [many, across, down, self.full as u8 as f32];
        for (i, b) in self.boxes.iter().enumerate() {
            u.0[row::PTS + BOXES + i] = *b;
        }
        let ([x, y, w, h], [sx, sy, r, _]) = (self.hole, self.stem);
        [many, x, y, w, h, sx, sy, r]
    }
}

#[cfg(test)]
#[path = "letters_tests.rs"]
mod tests;
