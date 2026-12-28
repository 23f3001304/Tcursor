use super::paint::{light, Paint, Rgb, NIGHT, PAPER};
use super::shapes::{LETTER, PICTURE};
use super::{Edge, Pen, FILL};
use crate::export::looks::ink::atlas::{grain, picture_grain, Cell, Key, GRAINS, RIMMED};
use crate::export::looks::ink::letters::block::{Align, Block, Room, Spot};
use crate::export::looks::ink::letters::fonts::pictured::PICTURED;
use crate::export::looks::ink::letters::fonts::Glyph;
use crate::export::looks::ink::letters::shape::needs;
use crate::export::looks::ink::letters::text::{Style, Text};
use std::collections::HashSet;
use std::ops::Range;

// A soft shadow under letters: how far it spreads, how far down it lies, how dark it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    pub by: f32,
    pub down: f32,
    pub alpha: f32,
    pub tone: Rgb,
}

impl Shade {
    // The shadow that keeps words of this colour readable on any picture: dark behind light words, and a
    // light glow behind dark ones.
    pub fn of(c: Rgb, k: f32) -> Shade {
        if light(c) > 0.34 {
            return Shade {
                by: 15.0,
                down: 8.0,
                alpha: 0.62 * k,
                tone: NIGHT,
            };
        }
        Shade {
            by: 13.0,
            down: 0.0,
            alpha: 0.85 * k,
            tone: PAPER,
        }
    }
}

// How an emoji is filled: with its own colours, in the colour of the words, or not at all. Everything else than
// a plain filling, such as a rim or a shadow, always takes its shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emoji {
    Own,
    Shape,
    Skip,
}

// Letters of this many pixels know a rim of this many ems around them, and still have sharp corners.
const NEAR_PX: f32 = 200.0;
const NEAR: f32 = 0.14;

impl Pen {
    // Sets words and keeps all their letters at hand, also those that come later.
    pub fn set(&mut self, words: &str, style: Style, size: f32, room: Room, align: Align) -> Block {
        self.adopt(Block::fit(Text::new(style, words), size, room, align))
    }

    // The same at one size, in as many lines as it takes.
    pub fn lines(
        &mut self,
        words: &str,
        style: Style,
        size: f32,
        wide: f32,
        align: Align,
    ) -> Block {
        self.adopt(Block::at(Text::new(style, words), size, wide, align))
    }

    // A block that was set without a pen.
    pub fn adopt(&mut self, block: Block) -> Block {
        self.know(&block);
        block
    }

    pub fn know(&mut self, block: &Block) {
        self.stock_text(&block.text, block.size);
    }

    fn stock_text(&mut self, text: &Text, size: f32) {
        let pieces = text.pieces.iter().map(|p| p.glyph);
        for glyph in text.signs.iter().map(|s| s.glyph).chain(pieces) {
            self.store(glyph, size);
        }
    }

    fn store(&mut self, glyph: Glyph, size: f32) {
        let px = size * self.page.k;
        self.keep(glyph, px, false);
        for far in [self.far, self.far.min(NEAR)] {
            self.keep(glyph, self.px(size, far), false);
        }
    }

    // Letters that come later, so that the atlas is whole from the start.
    pub fn stock(&mut self, letters: &str, style: Style, size: f32) {
        self.stock_all(std::iter::once(letters), style, size);
    }

    pub fn stock_all<'a>(&mut self, all: impl Iterator<Item = &'a str>, s: Style, size: f32) {
        let mut known = HashSet::new();
        let mut plain = 0u128;
        let (shaped, all): (Vec<&str>, Vec<&str>) = all.partition(|w| needs(w));
        for words in shaped {
            self.stock_text(&Text::new(s, words), size);
        }
        for c in all.into_iter().flat_map(str::chars) {
            let new = match c.is_ascii() {
                true => plain & (1 << c as u32) == 0,
                false => known.insert(c),
            };
            if c.is_ascii() {
                plain |= 1 << c as u32;
            }
            if let Some(g) = s.face().glyph(c).filter(|_| new) {
                self.store(g, size);
            }
        }
    }

    // The size whose grain knows this much around a letter's edge.
    fn px(&self, size: f32, far: f32) -> f32 {
        let own = size * self.page.k;
        let wide = |px: f32| {
            let g = GRAINS[grain(px) as usize];
            g.reach / g.em > far
        };
        [own, RIMMED, NEAR_PX, 1.0]
            .into_iter()
            .filter(|px| *px <= own)
            .find(|px| wide(*px))
            .unwrap_or(1.0)
    }

    // Keeps a letter in the atlas, whether it is drawn at this moment or not. An emoji is kept as a picture and
    // as a shape; `picture` says which of them the key is for.
    pub(super) fn keep(&mut self, glyph: Glyph, px: f32, picture: bool) -> Key {
        let shape = Cell {
            glyph,
            grain: grain(px),
            picture: false,
        };
        let own = Cell {
            grain: picture_grain(px),
            picture: true,
            ..shape
        };
        // A whole picture has no outline to keep.
        if !glyph.empty() && glyph.file != PICTURED {
            self.cells.entry(shape.key()).or_insert(shape);
        }
        if glyph.coloured() {
            self.cells.entry(own.key()).or_insert(own);
        }
        if picture { own } else { shape }.key()
    }

    // The letters `on` with the block's anchor at x, y. INVARIANT: letters that hang together are drawn as one
    // piece whenever all of them are, or their rims and shadows would show where they meet.
    fn signs(&mut self, b: &Block, on: Range<usize>, [x, y]: [f32; 2], e: Edge, p: Paint) {
        let mut i = on.start;
        while i < on.end {
            let s = b.spots[i];
            let whole = b.whole(i).filter(|w| w.end <= on.end);
            self.sign(b, &s, whole.is_some(), [x + s.x, y + s.y], e, p);
            i = whole.map_or(i + 1, |w| w.end);
        }
    }

    fn sign(&mut self, b: &Block, s: &Spot, whole: bool, [x, y]: [f32; 2], e: Edge, p: Paint) {
        let base = y + b.text.style.face().drop * b.size;
        let letter = &b.text.letters[s.letter];
        if let Some(piece) = letter.piece.filter(|_| whole) {
            return self.stamp(b.text.pieces[piece].glyph, [x, base], b.size, e, p);
        }
        for i in letter.signs.clone() {
            let s = b.text.signs[i];
            self.stamp(s.glyph, [x + s.x * b.size, base], b.size, e, p);
        }
    }

    fn stamp(&mut self, g: Glyph, [x, y]: [f32; 2], size: f32, e: Edge, p: Paint) {
        let picture = g.coloured() && e == FILL && self.emoji != Emoji::Shape;
        if g.empty() || (picture && self.emoji == Emoji::Skip) {
            return;
        }
        let kind = if picture { PICTURE } else { LETTER };
        let px = match self.far > 0.0 {
            true => self.px(size, e.soft.max(e.outer) / size),
            false if e != FILL => (size * self.page.k).min(RIMMED),
            false => size * self.page.k,
        };
        let (key, n) = (self.keep(g, px, picture), self.quads.len());
        self.quad(kind, [x, y, size, 0.0], [0.0; 4], self.dust, e, p);
        if self.quads.len() > n {
            self.letters.push((n as u32, key));
        }
    }

    // Letters of a block, drawn with the block's anchor at x, y.
    pub fn some(
        &mut self,
        b: &Block,
        on: Range<usize>,
        x: f32,
        y: f32,
        e: Edge,
        p: impl Into<Paint>,
    ) {
        self.signs(b, on, [x, y], e, p.into());
    }

    // Like `write`, without the letters that lie beside the page. For words that run by.
    pub fn seen(&mut self, b: &Block, x: f32, y: f32, e: Edge, p: impl Into<Paint>) {
        let (p, half) = (p.into(), self.page.size.map(|v| v / 2.0));
        for on in b.units() {
            let ([mx, my], [x0, x1]) = (b.mid(&on), b.span(on.clone()));
            let [cx, cy] = self.onto([x + mx, y + my]);
            let room = b.size + (x1 - x0);
            if (cx - half[0]).abs() < half[0] + room && (cy - half[1]).abs() < half[1] + room {
                self.signs(b, on, [x, y], e, p);
            }
        }
    }

    pub fn write(&mut self, b: &Block, x: f32, y: f32, p: impl Into<Paint>) {
        self.some(b, 0..b.spots.len(), x, y, FILL, p);
    }

    pub fn cast(&mut self, b: &Block, on: Range<usize>, x: f32, y: f32, s: Shade) {
        let p = Paint::from(s.tone).thin(s.alpha);
        self.some(b, on, x, y + s.down, Edge::soft(s.by), p);
    }

    // Letters that move as one, with their own middle at 0, 0, to be turned and scaled.
    pub fn letter(&mut self, b: &Block, on: &Range<usize>, e: Edge, p: impl Into<Paint>) {
        if on.len() == 1 {
            let s = b.spots[on.start];
            return self.sign(b, &s, false, [-s.wide / 2.0, 0.0], e, p.into());
        }
        let [x, y] = b.mid(on);
        self.signs(b, on.clone(), [-x, -y], e, p.into());
    }

    pub fn shade_letter(&mut self, b: &Block, on: &Range<usize>, s: Shade) {
        let was = self.at;
        self.shift(0.0, s.down);
        self.letter(b, on, Edge::soft(s.by), Paint::from(s.tone).thin(s.alpha));
        self.at = was;
    }

    // One sign in a cut of its own, with its middle at 0 and its baseline so many ems below.
    pub fn sole(&mut self, g: Glyph, size: f32, drop: f32, e: Edge, p: Paint) {
        self.stamp(g, [-g.wide * size / 2.0, drop * size], size, e, p);
    }

    // Any sign, with its middle at x and the middle of its line at y.
    pub fn glyph(&mut self, c: char, style: Style, size: f32, x: f32, y: f32, p: impl Into<Paint>) {
        self.any(c, style, size, [x, y], FILL, p);
    }

    pub fn any(
        &mut self,
        c: char,
        style: Style,
        size: f32,
        [x, y]: [f32; 2],
        e: Edge,
        p: impl Into<Paint>,
    ) {
        let face = style.face();
        if let Some(g) = face.glyph(c) {
            let at = [x - g.wide * size / 2.0, y + face.drop * size];
            self.stamp(g, at, size, e, p.into());
        }
    }
}
