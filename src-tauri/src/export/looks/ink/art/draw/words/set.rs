use crate::edit::words::ink::Side;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::{Style, Text};
use std::ops::Range;

const ROWS: usize = 12;
// The least space between two words, in ems, when their font has that much.
const AIR: f32 = 0.22;

pub struct Line<'a> {
    pub text: &'a str,
    pub style: Style,
    pub size: f32,
    pub side: Side,
    // The room it has. With no height it takes what it needs.
    pub wide: Option<f32>,
    pub high: Option<f32>,
}

// Words of one kind of letters. `at` is where the block's anchor lies, and `words` are the letters of each word
// with its number in the whole text.
pub struct Put {
    pub block: Block,
    pub at: [f32; 2],
    pub star: bool,
    pub words: Vec<(usize, Range<usize>)>,
}

// All words of a text around 0, 0: the left, middle or right of their lines, and the middle of their height. They
// are `k` times as large as in the drawing.
pub struct Laid {
    pub all: Vec<Put>,
    pub k: f32,
}

impl Laid {
    pub fn words(&self) -> usize {
        let last = |p: &Put| p.words.last().map_or(0, |w| w.0 + 1);
        self.all.iter().map(last).max().unwrap_or(0)
    }

    pub fn wide(&self) -> f32 {
        let one = |p: &Put| {
            let [a, b] = p.block.span(0..p.block.spots.len());
            [a + p.at[0], b + p.at[0]]
        };
        let there = self.all.iter().filter(|p| !p.block.spots.is_empty());
        let both = there
            .map(one)
            .reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]);
        both.map_or(0.0, |[a, b]| (b - a) / self.k)
    }
}

fn parted(b: &Block, from: usize) -> Vec<(usize, Range<usize>)> {
    let mut out: Vec<(usize, Range<usize>)> = Vec::new();
    for (i, s) in b.spots.iter().enumerate() {
        match out.last_mut().filter(|w| w.0 == from + s.word) {
            Some(w) => w.1.end = i + 1,
            None => out.push((from + s.word, i..i + 1)),
        }
    }
    out
}

// Letters set close must not pull their words together: these stay as far apart as their font has them, or this.
fn apart(mut t: Text) -> Text {
    let track = t.style.track;
    if track < 0.0 {
        for w in t.words.iter_mut().filter(|w| w.gap > 0.0) {
            w.gap = w.gap.max((w.gap - track).min(AIR) - track);
        }
    }
    t
}

// Another line comes before smaller letters, so texts side by side keep one size.
fn one(w: &Line, text: &str, size: f32, k: f32) -> Block {
    let align = match w.side {
        Side::Left => Align::Left,
        Side::Middle => Align::Middle,
        Side::Right => Align::Right,
    };
    let text = apart(Text::new(w.style, text));
    let Some(wide) = w.wide.map(|wide| (wide * k).max(1.0)) else {
        return Block::at(text, size, f32::MAX, align);
    };
    let plain = Block::at(text.clone(), size, wide, align);
    let low = w.high.is_none_or(|h| plain.high <= h * k * 1.02);
    if plain.size >= size * 0.999 && low {
        return plain;
    }
    let high = w.high.map_or(f32::MAX, |h| h * k);
    let room = Room {
        wide,
        high,
        rows: ROWS,
    };
    Block::fit(text, size, room, align)
}

pub fn laid(w: &Line, k: f32) -> Laid {
    let lines: Vec<&str> = w.text.lines().filter(|t| !t.trim().is_empty()).collect();
    let set = |size: f32| -> Vec<Block> { lines.iter().map(|t| one(w, t, size, k)).collect() };
    let high = |all: &[Block]| all.iter().map(|b| b.high).sum::<f32>();
    let size = w.size * k;
    let mut blocks = set(size);
    let least = blocks.iter().map(|b| b.size).fold(size, f32::min);
    let much = w
        .high
        .map_or(1.0, |h| (h * k / high(&blocks).max(1.0)).min(1.0));
    if least * much < size * 0.999 {
        blocks = set(least * much);
    }
    let mut top = -high(&blocks) / 2.0;
    let mut said = 0;
    let put = |block: Block| {
        let mid = top + block.high / 2.0;
        top += block.high;
        let words = parted(&block, said);
        said += block.text.words.len();
        Put {
            block,
            at: [0.0, mid],
            star: false,
            words,
        }
    };
    let all = blocks.into_iter().map(put).collect();
    Laid { all, k }
}

// How wide these words are at this size.
pub fn wide(text: &str, style: Style, size: f32) -> f32 {
    let one = |t: &str| Block::at(Text::new(style, t), size.max(0.1), f32::MAX, Align::Left).wide;
    text.lines().map(one).fold(0.0, f32::max)
}
