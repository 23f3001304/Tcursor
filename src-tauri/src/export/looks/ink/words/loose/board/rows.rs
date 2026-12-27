use super::{FACE, GAP, LINE, SIZE};
use crate::export::looks::ink::letters::block::{Align, Block};
use crate::export::looks::ink::letters::shape::needs;
use crate::export::looks::ink::letters::text::order::order;
use crate::export::looks::ink::letters::text::Text;
use std::ops::Range;

// What a tile shows when it stands still: a sign, or letters of a line that have to stay together.
#[derive(Clone, PartialEq)]
pub enum Face {
    Sign(char),
    Letters(Range<usize>),
}

#[derive(Clone)]
pub struct Cell {
    pub face: Face,
    // How many columns it takes.
    pub wide: usize,
    level: u8,
}

pub fn blank(level: u8) -> Cell {
    Cell {
        face: Face::Sign(' '),
        wide: 1,
        level,
    }
}

pub fn columns(cells: &[Cell]) -> usize {
    cells.iter().map(|c| c.wide).sum()
}

// The tiles of each word, and the level of the space in front of it. Every letter gets a tile, but a word of a
// script that joins its letters has a wide one for itself: gaps in it would look like spaces.
fn words(text: &str) -> Vec<(u8, Vec<Cell>)> {
    if !needs(text) {
        let sign = |c| Cell {
            face: Face::Sign(c),
            ..blank(0)
        };
        let upper = |w: &str| w.chars().flat_map(char::to_uppercase).map(sign).collect();
        return text.split_whitespace().map(|w| (0, upper(w))).collect();
    }
    let b = Block::fit(Text::new(FACE, text), 1.0, LINE, Align::Left);
    let mut out: Vec<(u8, Vec<Cell>)> = Vec::new();
    for w in &b.text.words {
        if w.gap > 0.0 || out.is_empty() {
            out.push((w.air, Vec::new()));
        }
        let cell = |on: Range<usize>| {
            let [x0, x1] = b.span(on.clone());
            let wide = match w.strung {
                true => ((x1 - x0) * SIZE + 0.24).ceil(),
                false => (x1 - x0).round().max(1.0),
            };
            Cell {
                face: Face::Letters(on),
                wide: wide as usize,
                level: w.level,
            }
        };
        let own = &mut out.last_mut().expect("made above").1;
        match w.strung {
            true => own.push(cell(w.letters.clone())),
            false => own.extend(w.letters.clone().map(|i| cell(i..i + 1))),
        }
    }
    out
}

// Words in rows of at most `n` columns, as they stand from left to right. A word that is too long is cut.
fn rows(words: &[(u8, Vec<Cell>)], n: usize) -> Vec<Vec<Cell>> {
    let mut out: Vec<Vec<Cell>> = Vec::new();
    for (air, word) in words {
        let mut parts: Vec<Vec<Cell>> = Vec::new();
        for cell in word {
            let wide = cell.wide.min(n);
            let cell = Cell {
                wide,
                ..cell.clone()
            };
            match parts.last_mut() {
                Some(p) if columns(p) + wide <= n => p.push(cell),
                _ => parts.push(vec![cell]),
            }
        }
        for part in parts {
            match out.last_mut() {
                Some(row) if columns(row) + 1 + columns(&part) <= n => {
                    row.push(blank(*air));
                    row.extend(part);
                }
                _ => out.push(part),
            }
        }
    }
    let turned = |row: &Vec<Cell>| {
        let levels: Vec<u8> = row.iter().map(|c| c.level).collect();
        order(&levels).into_iter().map(|i| row[i].clone()).collect()
    };
    out.iter().map(turned).collect()
}

pub struct Tiles {
    // Each row says which of the two texts it is from.
    pub rows: Vec<(Vec<Cell>, usize)>,
    pub columns: usize,
    pub wide: f32,
}

// The largest tiles, up to `wide`, with which all rows fit.
pub fn tiles(texts: [&str; 2], wide: f32, [w, h]: [f32; 2]) -> Tiles {
    let texts = texts.map(words);
    let longest = texts.iter().flatten().map(|w| columns(&w.1)).max();
    let mut wide = wide;
    loop {
        let n = ((w / wide) as usize).max(1);
        let [one, two] = [0, 1].map(|i| rows(&texts[i], n).into_iter().map(move |r| (r, i)));
        let all: Vec<_> = one.chain(two).collect();
        let most = all.iter().map(|r| columns(&r.0)).max().unwrap_or(0);
        let whole = longest.is_none_or(|l| l <= n) || wide < 44.0;
        if whole && all.len() as f32 * (wide * 1.42 + GAP) <= h || wide < 16.0 {
            return Tiles {
                rows: all,
                columns: most,
                wide,
            };
        }
        wide *= 0.94;
    }
}
