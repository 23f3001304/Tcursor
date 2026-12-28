pub mod colr;
pub mod cut;
pub mod drawn;
mod files;
mod letter;
pub mod made;
pub mod pictured;

use cut::Cut;
pub use files::{file, has, place, EMOJI, FLEX, FLEX_MORE};
use files::{BOLD, FILES, HAND, ITALIC, MEDIUM, OWN};
use letter::glyph;
pub use letter::{kern, upm, Glyph};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

// The kinds of letters a look can be set in: four in the order of the catalogue's choices, and the variable
// font in any cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Font {
    Rounded,
    Classic,
    Typewriter,
    Poster,
    Italic,
    Hand,
    Flex(Cut),
}

pub const FONTS: [Font; 4] = [Font::Rounded, Font::Classic, Font::Typewriter, Font::Poster];

fn first(font: Font, heavy: bool) -> usize {
    match (font, heavy) {
        (Font::Rounded, true) => BOLD,
        (Font::Rounded, false) => MEDIUM,
        (Font::Classic, true) => 2,
        (Font::Classic, false) => 3,
        (Font::Typewriter, true) => 4,
        (Font::Typewriter, false) => 5,
        (Font::Poster, _) => 6,
        (Font::Italic, heavy) => ITALIC + heavy as usize,
        (Font::Hand, heavy) => HAND + heavy as usize,
        (Font::Flex(_), _) => FLEX,
    }
}

// The usual letters in their heavy cut.
pub fn bold() -> Option<&'static ab_glyph::FontRef<'static>> {
    file(BOLD)
}

// The fonts that may have a letter which the wanted one does not have.
fn help(c: char) -> impl Iterator<Item = usize> {
    (OWN..FLEX).filter(move |&i| FILES[i].holds.contains(&(c as u32)))
}

// A set of letters in one font and weight.
pub struct Face {
    first: usize,
    cut: Cut,
    // How far the baseline lies below the middle of a line, in ems.
    pub drop: f32,
    known: Mutex<HashMap<char, Option<Glyph>>>,
}

impl Face {
    fn new(font: Font, heavy: bool) -> Face {
        let first = first(font, heavy);
        let first = if file(first).is_some() { first } else { OWN };
        let cut = match font {
            Font::Flex(cut) => cut,
            _ => Cut::default(),
        };
        let tall = |c| glyph(first, c, cut).map_or(0.6, |g| -g.ink[1]);
        Face {
            first,
            cut,
            drop: (tall('H') + tall('x')) / 4.0,
            known: Mutex::new(HashMap::new()),
        }
    }

    // The letter from this face, or else from the first font that has it.
    pub fn glyph(&self, c: char) -> Option<Glyph> {
        let mut known = self.known.lock().unwrap_or_else(|e| e.into_inner());
        *known.entry(c).or_insert_with(|| {
            let more = (self.first == FLEX).then_some(FLEX_MORE);
            let all = std::iter::once(self.first).chain(more).chain(help(c));
            all.into_iter().find_map(|i| glyph(i, c, self.cut))
        })
    }

    // The first font of Windows that has this letter: only those can be shaped.
    pub fn shapes(&self, c: char) -> Option<usize> {
        std::iter::once(self.first)
            .chain(help(c))
            .find(|&i| place(i).is_some() && has(i, c))
    }
}

pub fn face(font: Font, weight: u16) -> &'static Face {
    static FACES: [OnceLock<Face>; 12] = [const { OnceLock::new() }; 12];
    let heavy = weight >= 600;
    let nth = match font {
        Font::Rounded => 0,
        Font::Classic => 1,
        Font::Typewriter => 2,
        Font::Poster => 3,
        Font::Italic => 4,
        Font::Hand => 5,
        Font::Flex(cut) => return flex(cut),
    };
    FACES[nth * 2 + heavy as usize].get_or_init(|| Face::new(font, heavy))
}

// INVARIANT: only the cut a text rests in has a face, so there are few of them. Letters in motion are cut from
// that one with `Glyph::recut`.
fn flex(cut: Cut) -> &'static Face {
    static CUTS: Mutex<Option<HashMap<Cut, &'static Face>>> = Mutex::new(None);
    let mut all = CUTS.lock().unwrap_or_else(|e| e.into_inner());
    let all = all.get_or_insert_default();
    all.entry(cut)
        .or_insert_with(|| Box::leak(Box::new(Face::new(Font::Flex(cut), true))))
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
