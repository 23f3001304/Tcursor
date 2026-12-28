mod air;
mod flow;
pub mod order;

pub use air::aired;

use super::fonts::{face, kern, Face, Font, Glyph};
use super::shape::needs;
use super::shape::signs::{alone, binds, closes, hidden, joins, leads};
use std::ops::Range;

// How words are set. `track` is the space added after every letter and `leap` the way from one line to
// the next, both in ems. With `even` all figures take as much room as the widest one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub font: Font,
    pub weight: u16,
    pub track: f32,
    pub leap: f32,
    pub even: bool,
}

impl Style {
    pub fn face(&self) -> &'static Face {
        face(self.font, self.weight)
    }

    // The room of the widest figure when `c` is one and all are to be as wide.
    fn figure(&self, c: char) -> Option<f32> {
        let wide = |c: char| self.face().glyph(c).map_or(0.0, |g| g.wide);
        (self.even && c.is_ascii_digit()).then(|| ('0'..='9').map(wide).fold(0.0, f32::max))
    }
}

// A drawn sign and how far right of its letter's left edge it stands.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub glyph: Glyph,
    pub x: f32,
}

// What moves as one: a letter with its accents.
#[derive(Clone, Debug)]
pub struct Letter {
    pub signs: Range<usize>,
    pub x: f32,
    pub wide: f32,
    // The piece it hangs together with, by its place in `Text::pieces`.
    pub piece: Option<usize>,
}

// Letters that touch each other, as in Arabic. `glyph` has one outline around all of them; its baseline
// starts at the left edge of the first one.
#[derive(Clone, Debug)]
pub struct Piece {
    pub letters: Range<usize>,
    pub glyph: Glyph,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub letters: Range<usize>,
    pub wide: f32,
    // The space in front of it: none when a line may break here without one, as in Chinese.
    pub gap: f32,
    // How deep it lies in texts of the other direction (odd ones run to the left), and so does its gap.
    pub level: u8,
    pub air: u8,
    // It belongs to the word before it: no line breaks between them.
    pub tied: bool,
    // Its script joins letters, as Arabic and Devanagari do.
    pub strung: bool,
}

// Words measured in ems, not yet set into lines.
#[derive(Clone, Debug)]
pub struct Text {
    pub style: Style,
    pub signs: Vec<Sign>,
    pub letters: Vec<Letter>,
    pub words: Vec<Word>,
    pub pieces: Vec<Piece>,
    // Whether the whole text is read from the right.
    pub back: bool,
    // How far shaped letters go above and below the middle of the line, in ems; 0 for others.
    pub tall: [f32; 2],
}

// What is known while a word grows.
#[derive(Default)]
struct Add {
    gap: f32,
    open: bool,
    was: Option<Glyph>,
    bound: bool,
    // The letter before was one that hangs together with others: no space goes behind it.
    strung: bool,
    level: u8,
    air: u8,
    tied: bool,
}

impl Text {
    pub fn new(style: Style, words: &str) -> Text {
        if needs(words) {
            return flow::known(style, words);
        }
        let mut t = Text::blank(style);
        let gap = style.face().glyph(' ').map_or(0.25, |g| g.wide) + style.track;
        for w in words.split_whitespace() {
            let mut add = Add {
                gap,
                ..Default::default()
            };
            w.chars().for_each(|c| t.add(c, &mut add));
        }
        t
    }

    fn blank(style: Style) -> Text {
        Text {
            style,
            signs: Vec::new(),
            letters: Vec::new(),
            words: Vec::new(),
            pieces: Vec::new(),
            back: false,
            tall: [0.0; 2],
        }
    }

    fn add(&mut self, c: char, add: &mut Add) {
        if hidden(c) {
            return;
        }
        let Some(glyph) = self.style.face().glyph(c) else {
            return;
        };
        let part = add.open && (joins(c) || add.bound);
        add.bound = binds(c);
        if part {
            self.join(glyph, leads(c));
            add.was = None;
            return;
        }
        if alone(c) && !closes(c) {
            add.open = false;
        }
        let track = self.style.track;
        let figure = self.style.figure(c);
        let x = self.open(add).wide + add.was.map_or(0.0, |w| kern(&w, &glyph));
        let x = if add.strung { x - track } else { x };
        let room = figure.unwrap_or(glyph.wide);
        self.stand(glyph, x, room + track);
        let own = self.signs.len() - 1;
        self.signs[own].x = (room - glyph.wide) / 2.0;
        (add.was, add.strung) = (Some(glyph).filter(|_| figure.is_none()), false);
    }

    // The word that grows, or a new one.
    fn open(&mut self, add: &mut Add) -> &Word {
        if !add.open {
            let at = self.letters.len();
            self.words.push(Word {
                letters: at..at,
                wide: 0.0,
                gap: std::mem::take(&mut add.gap),
                level: add.level,
                air: std::mem::replace(&mut add.air, add.level),
                tied: std::mem::take(&mut add.tied),
                strung: false,
            });
            (add.open, add.was, add.strung) = (true, None, false);
        }
        self.words.last().expect("a word was opened")
    }

    fn stand(&mut self, glyph: Glyph, x: f32, wide: f32) {
        let at = self.signs.len();
        self.signs.push(Sign { glyph, x: 0.0 });
        self.letters.push(Letter {
            signs: at..at + 1,
            x,
            wide,
            piece: None,
        });
        let word = self.words.last_mut().expect("a word was opened");
        word.wide = x + wide;
        word.letters.end += 1;
    }

    fn join(&mut self, glyph: Glyph, leads: bool) {
        let (Some(letter), Some(word)) = (self.letters.last_mut(), self.words.last_mut()) else {
            return;
        };
        let x = if leads { 0.0 } else { letter.wide };
        if leads {
            for s in &mut self.signs[letter.signs.clone()] {
                s.x += glyph.wide;
            }
        }
        self.signs.push(Sign { glyph, x });
        letter.signs.end += 1;
        letter.wide += glyph.wide;
        word.wide += glyph.wide;
    }

    pub fn empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn widest(&self) -> f32 {
        let one = |i| self.held(i).1;
        (0..self.words.len()).map(one).fold(0.0, f32::max)
    }

    // The first letters of a word from `from` on that are no wider than `most`. Letters that hang together
    // stay so when there is a choice.
    fn cut(&self, from: usize, end: usize, most: f32) -> usize {
        let all = &self.letters;
        let wide = |to: usize| {
            let (a, b) = (&all[from], &all[to]);
            (b.x + b.wide - a.x).max(a.x + a.wide - b.x)
        };
        let mut to = from + 1;
        while to < end && wide(to) <= most {
            to += 1;
        }
        let whole = |to: usize| match all.get(to).filter(|_| to < end) {
            Some(l) => l.piece.is_none() || l.piece != all[to - 1].piece,
            None => true,
        };
        (from + 1..=to).rev().find(|&t| whole(t)).unwrap_or(to)
    }

    // Cuts words that are wider than `most`, so that a line can break inside them.
    pub fn split(&mut self, most: f32) {
        if self.widest() <= most {
            return;
        }
        for i in 0..self.words.len() {
            let (to, wide) = self.held(i);
            if wide > most {
                self.words[i..to].iter_mut().for_each(|w| w.tied = false);
            }
        }
        let mut out = Vec::with_capacity(self.words.len() + 4);
        for mut w in std::mem::take(&mut self.words) {
            let (mut from, end) = (w.letters.start, w.letters.end);
            while from < end {
                let to = self.cut(from, end, most);
                let x0 = self.letters[from].x.min(self.letters[to - 1].x);
                let torn = self.letters.get(to).filter(|_| to < end);
                let torn = torn.and_then(|l| l.piece);
                let torn = torn.filter(|p| self.letters[to - 1].piece == Some(*p));
                for l in &mut self.letters[from..to] {
                    l.x -= x0;
                }
                if torn.is_some() {
                    let own = self.letters[from..end].iter_mut();
                    own.filter(|l| l.piece == torn).for_each(|l| l.piece = None);
                }
                let right = |i: usize| self.letters[i].x + self.letters[i].wide;
                let wide = right(from).max(right(to - 1));
                out.push(Word {
                    letters: from..to,
                    wide,
                    ..w
                });
                (w.gap, w.air, w.tied) = (0.0, w.level, false);
                from = to;
            }
        }
        self.words = out;
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
