mod emoji;
pub mod signs;
#[cfg_attr(not(windows), path = "elsewhere.rs")]
mod windows;

use super::fonts::made::Part;
use super::fonts::{file, has, upm, Face, EMOJI};
use ab_glyph::{Font, GlyphId};
use emoji::{coloured, emoji};
use signs::*;
use windows::{analyse, shape, Cluster, Unit};

pub enum Bit {
    // A sign that only stands after the one before it.
    Sign(char),
    // What is drawn as one letter: its glyphs with their places from its left end, in ems.
    Letter {
        parts: Vec<Part>,
        wide: f32,
        strung: bool,
        coloured: bool,
    },
}

// Letters that follow each other without a space, all in one direction, in reading order.
pub struct Run {
    // How deep it lies in texts of the other direction: odd ones run to the left.
    pub level: u8,
    // The level of the space in front of it, if there is one.
    pub air: Option<u8>,
    // Without a space, a line may still break in front of it unless it is tied.
    pub tied: bool,
    pub bits: Vec<Bit>,
}

pub struct Flow {
    pub back: bool,
    pub runs: Vec<Run>,
}

// An emoji is made a little smaller than its font has it, and moved up to the middle of the capitals.
const EMOJI_SIZE: f32 = 0.88;
const EMOJI_UP: f32 = 0.02;
// Its font leaves more empty room at both sides than letters have.
const EMOJI_AIR: f32 = 0.1;

pub fn needs(words: &str) -> bool {
    let one = |c| shaped(c) || coloured(c) || matches!(c, '\u{fe0f}' | '\u{20e3}');
    words.chars().any(one)
}

// How many bytes of a text are shaped together with its first letter.
fn reach(s: &str, units: &[Unit], font: usize) -> usize {
    let mut at = 0;
    for (i, c) in s.char_indices() {
        let part = matches!(c, '\u{200c}' | '\u{200d}') || joins(c);
        let own = part || (shaped(c) && has(font, c));
        if i > 0 && !(own && units[at].goes_with(&units[0])) {
            return i;
        }
        at += c.len_utf16();
    }
    s.len()
}

// Scripts without spaces between their words: DirectWrite knows where a line may break.
fn unspaced(c: char) -> bool {
    matches!(c as u32, 0x0E00..=0x109F | 0x1780..=0x17FF | 0x1A20..=0x1AAF | 0xA9E0..=0xA9FF | 0xAA60..=0xAA7F)
}

fn parts(font: usize, c: &Cluster) -> Vec<Part> {
    let drawn = |id| file(font).is_some_and(|f| f.outline(GlyphId(id)).is_some());
    let one = |&(id, [x, y]): &(u16, [f32; 2])| Part {
        file: font as u8,
        id,
        x,
        y,
        k: 1.0,
    };
    let all = c.glyphs.iter().filter(|g| drawn(g.0));
    all.map(one).collect()
}

// An emoji with all that belongs to it. When its font cannot put it together, its parts stand side by side.
fn picture(s: &str) -> Option<Bit> {
    let font = file(EMOJI)?;
    let one = |c: char| {
        let id = font.glyph_id(c);
        let wide = font.h_advance_unscaled(id) / upm(font);
        (id.0 != 0).then_some((vec![(id.0, [0.0; 2])], wide))
    };
    let several = || {
        let text: Vec<u16> = s.encode_utf16().collect();
        let units = analyse(&text, false)?;
        let all = shape(EMOJI, &text, &units[0], false)?;
        Some(all.into_iter().map(|c| (c.glyphs, c.wide)).collect())
    };
    let seen: Vec<char> = s.chars().filter(|c| *c != '\u{fe0f}').collect();
    let all: Vec<_> = match seen[..] {
        [c] => vec![one(c)?],
        _ => several().unwrap_or_else(|| seen.into_iter().filter_map(one).collect()),
    };
    let (mut parts, mut wide) = (Vec::new(), 0.0);
    for (glyphs, step) in all {
        let drawn = glyphs.into_iter().map(|(id, [x, y])| Part {
            file: EMOJI as u8,
            id,
            x: (wide + x - EMOJI_AIR) * EMOJI_SIZE,
            y: y * EMOJI_SIZE - EMOJI_UP,
            k: EMOJI_SIZE,
        });
        parts.extend(drawn.filter(|p| !p.outlines().is_empty()));
        wide += step;
    }
    (!parts.is_empty()).then_some(Bit::Letter {
        parts,
        wide: (wide - 2.0 * EMOJI_AIR) * EMOJI_SIZE,
        strung: false,
        coloured: true,
    })
}

impl Flow {
    // The parts of a text in the order in which they are read, each with its direction.
    pub fn new(face: &Face, words: &str) -> Flow {
        let text: Vec<u16> = words.encode_utf16().collect();
        let found = analyse(&text, reads_back(words));
        let back = reads_back(words) && found.is_some();
        let units = found.unwrap_or_else(|| vec![Unit::default(); text.len()]);
        let runs = Vec::new();
        let mut flow = Flow { back, runs };
        let (mut i, mut at, mut air) = (0, 0, Some(back as u8));
        while let Some(c) = words[i..].chars().next() {
            let (rest, level) = (&words[i..], units[at].level);
            let mut long = c.len_utf8();
            if c.is_whitespace() {
                air = Some(level);
            } else if let Some((n, bit)) = emoji(rest).and_then(|n| Some((n, picture(&rest[..n])?)))
            {
                flow.push(bit, level, &mut air, false);
                long = n;
            } else if let Some(font) = face.shapes(c).filter(|_| shaped(c)) {
                long = reach(rest, &units[at..], font);
                let to = at + rest[..long].encode_utf16().count();
                flow.shape(font, &rest[..long], &text[at..to], &units[at..to], &mut air);
            } else if !hidden(c) {
                let c = if level % 2 == 1 { turned(c) } else { c };
                flow.push(Bit::Sign(c), level, &mut air, false);
            }
            at += words[i..i + long].encode_utf16().count();
            i += long;
        }
        flow
    }

    fn push(&mut self, bit: Bit, level: u8, air: &mut Option<u8>, breaks: bool) {
        let same = self.runs.last().is_some_and(|r| r.level == level);
        if air.is_some() || breaks || !same {
            self.runs.push(Run {
                level,
                tied: air.is_none() && !breaks,
                air: air.take(),
                bits: Vec::new(),
            });
        }
        self.runs.last_mut().expect("made above").bits.push(bit);
    }

    fn shape(&mut self, font: usize, s: &str, text: &[u16], units: &[Unit], air: &mut Option<u8>) {
        let (level, back) = (units[0].level, units[0].level % 2 == 1);
        let Some(all) = shape(font, text, &units[0], back) else {
            for c in s.chars().filter(|c| !hidden(*c)) {
                self.push(Bit::Sign(c), level, air, false);
            }
            return;
        };
        let first = s.chars().next().unwrap_or(' ');
        let (strung, free) = (strung(first), unspaced(first));
        for c in all {
            if c.glyphs.iter().any(|g| g.0 == 0) {
                continue;
            }
            let parts = parts(font, &c);
            if c.wide < 1e-4 {
                self.under(&parts, back);
                continue;
            }
            let breaks = free && c.on.start > 0 && units[c.on.start].breaks;
            let bit = Bit::Letter {
                parts,
                wide: c.wide,
                strung,
                coloured: false,
            };
            self.push(bit, level, air, breaks);
        }
    }

    // A mark that takes no place of its own goes to the letter before it.
    fn under(&mut self, marks: &[Part], back: bool) {
        let last = self.runs.last_mut().and_then(|r| r.bits.last_mut());
        if let Some(Bit::Letter { parts, wide, .. }) = last {
            let x = if back { 0.0 } else { *wide };
            parts.extend(marks.iter().map(|p| p.right(x)));
        }
    }
}

// Whether this computer can shape these letters. Not every one has all fonts of Windows.
#[cfg(test)]
pub fn known(words: &str) -> bool {
    use super::fonts::{face, Font as Kind};
    let face = face(Kind::Rounded, 780);
    let mut all = words.chars().filter(|c| shaped(*c) && !hidden(*c));
    cfg!(windows) && all.all(|c| face.shapes(c).is_some())
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;
