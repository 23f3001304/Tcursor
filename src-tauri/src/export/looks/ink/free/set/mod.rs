mod block;
pub mod flow;
pub mod path;
pub mod said;
mod stand;
mod typed;

use super::act::plain;
use crate::edit::words::ink::{Accent, Face};
use crate::edit::words::place::Path;
use crate::edit::words::Words;
use crate::export::looks::ink::letters::block::Block;
use crate::export::looks::ink::letters::fonts::cut::{Axes, Cut};
use crate::export::looks::ink::letters::fonts::{Font, Glyph};
use crate::export::looks::ink::letters::text::Style;
use said::{Count, Run};
use std::ops::Range;
use typed::{fitted, kept, Fit, Typed};

// Everything that moves as one letter: a letter with its accents, or letters that hang together.
#[derive(Clone, Debug)]
pub struct Bit {
    pub block: usize,
    pub on: Range<usize>,
    // Its middle: along the line, and the line's own middle.
    pub mid: [f32; 2],
    pub wide: f32,
    // How much of the line it takes, which is as wide as it is unless something closes up around it.
    pub takes: f32,
    // How far beside that place it is drawn.
    pub aside: f32,
    pub size: f32,
    pub word: usize,
    pub line: usize,
    pub accent: bool,
    // Its place in a number that counts: which one, and how many signs stand behind it.
    pub count: Option<(usize, usize)>,
    // The letter itself when it is one that can be cut to any weight and width.
    pub own: Option<Glyph>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub on: [f32; 4],
    pub bits: Range<usize>,
}

// Words set into lines around 0, 0. There is one block for each run of one kind of letters.
#[derive(Clone, Debug, Default)]
pub struct Set {
    pub blocks: Vec<Block>,
    pub bits: Vec<Bit>,
    pub rows: Vec<Row>,
    pub counts: Vec<Count>,
    pub words: usize,
    // What the words say, as `act::plain` writes it. Nothing when they cannot be told apart.
    pub said: Vec<String>,
    pub wide: f32,
    pub high: f32,
    // The size of the plain letters after everything was made to fit.
    pub size: f32,
}

pub fn font(name: &str, a: Axes) -> Font {
    match name {
        "classic" => Font::Classic,
        "typewriter" => Font::Typewriter,
        "poster" => Font::Poster,
        "italic" => Font::Italic,
        "hand" => Font::Hand,
        _ => Font::Flex(Cut::of(a)),
    }
}

fn axes(f: &Face) -> Axes {
    Axes {
        weight: f.weight as f32,
        width: f.width,
        slant: f.slant,
        round: f.round,
    }
}

pub fn style(f: &Face) -> Style {
    Style {
        font: font(&f.font, axes(f)),
        weight: f.weight,
        track: f.space,
        leap: f.leap,
        even: false,
    }
}

fn accented(f: &Face, a: &Accent) -> Style {
    let own = axes(f);
    let weight = a.weight.unwrap_or(f.weight);
    let own = Axes {
        weight: weight as f32,
        width: a.width.unwrap_or(own.width),
        slant: a.slant.unwrap_or(own.slant),
        ..own
    };
    Style {
        font: font(a.font.as_deref().unwrap_or(&f.font), own),
        weight,
        ..style(f)
    }
}

// A word that is too long for its line gets smaller. Only below this size, or below half of what was asked for,
// is it cut in two.
const READABLE: f32 = 54.0;

fn said(lines: &[Vec<Run>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (nth, r) in lines.iter().flat_map(|l| l.iter().enumerate()) {
        for (k, word) in r.text.split_whitespace().enumerate() {
            match out.last_mut().filter(|_| k == 0 && nth > 0 && !r.gap) {
                Some(last) => last.push_str(&plain(word)),
                None => out.push(plain(word)),
            }
        }
    }
    out
}

impl Set {
    // The words of these typed lines, no wider and no higher than this.
    pub fn of(lines: &[Vec<Run>], w: &Words, room: [f32; 2]) -> Set {
        let blocked = w.face.block && w.spot.path != Path::Circle;
        let fit = |all: &[Typed]| match blocked {
            true => block::fitted(all, &w.face, room[0]),
            false => fitted(all, &w.face, room[0], w.spot.path == Path::Circle),
        };
        Set::with(lines, w, room, false, fit)
    }

    // The same in as many lines as they need to keep their size, with words that stay apart.
    pub fn kept(lines: &[Vec<Run>], w: &Words, room: [f32; 2]) -> Set {
        Set::with(lines, w, room, true, |all| kept(all, &w.face, room[0]))
    }

    fn with(
        lines: &[Vec<Run>],
        w: &Words,
        [wide, high]: [f32; 2],
        airy: bool,
        fit: impl FnOnce(&[Typed]) -> Vec<Fit>,
    ) -> Set {
        let mut set = Set::default();
        let mut typed: Vec<Typed> = Vec::new();
        for l in lines {
            let blocked = w.face.block && w.spot.path != Path::Circle;
            let own = blocked.then(|| block::cut(l, w, wide));
            typed.push(Typed::of(l, own.as_ref().unwrap_or(w), &mut set.counts));
        }
        let least = (w.face.size * 1080.0 * 0.5).min(READABLE);
        for t in &mut typed {
            let k = t.pieces.iter().map(|p| p.k).fold(1.0, f32::max);
            for p in &mut t.pieces {
                p.text.split((wide / (least * k)).max(1.0));
            }
            if airy {
                t.air();
            }
            t.hold(style(&w.face));
        }
        let mut fits = fit(&typed);
        let tall = |t: &Typed, f: &Fit| {
            let lines = f.lines.iter().map(|l| t.tall(l.0.clone()));
            lines
                .sum::<f32>()
                .max(if f.lines.is_empty() { 0.5 } else { 0.0 })
                * f.size
        };
        let all: f32 = typed.iter().zip(&fits).map(|(t, f)| tall(t, f)).sum();
        let k = (high / all.max(1.0)).min(1.0);
        fits.iter_mut().for_each(|f| f.size *= k);
        (set.high, set.size) = (all * k, fits.iter().map(|f| f.size).fold(0.0, f32::max));
        let mut y = -set.high / 2.0;
        for (t, f) in typed.into_iter().zip(fits) {
            let next = y + tall(&t, &f);
            set.stand(t, f, &mut y);
            y = next;
        }
        set.wide = set
            .rows
            .iter()
            .map(|r| r.on[2] - r.on[0])
            .fold(0.0, f32::max);
        set.align(w.face.side);
        set.said = said(lines);
        if set.said.len() != set.words {
            set.said.clear();
        }
        set
    }
}

#[cfg(test)]
#[path = "set_tests.rs"]
mod tests;
