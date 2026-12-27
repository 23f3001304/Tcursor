mod rows;

use super::{sign, SIGNS};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{leave, plain, rnd};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::shape::needs;
use crate::export::looks::ink::letters::text::{Style, Text};
use crate::export::looks::ink::pen::paint::{hex, Paint, Rgb, NIGHT, PAPER};
use crate::export::looks::ink::pen::shapes::about;
use crate::export::looks::ink::pen::{Pen, FILL};
use rows::{blank, columns, tiles, Cell, Face};

const FRAME: Rgb = hex(0x0b111c);
const UPPER: Rgb = hex(0x26303f);
const LOWER: Rgb = hex(0x1e2733);
const FACE: Style = plain(780, 0.0, 1.0);
const GAP: f32 = 14.0;
// How large a letter is beside the width of its tile.
const SIZE: f32 = 0.98;
const MOST: usize = 160;

const LINE: Room = Room {
    wide: 1e6,
    high: 1e6,
    rows: 1,
};

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let [w, h] = pen.page.size;
    let cut = |key| {
        let words = said(n, key).chars().take(MOST).collect::<String>();
        if needs(&words) {
            words.to_uppercase()
        } else {
            words
        }
    };
    let texts = [cut("text"), cut("text2")];
    let room = [w - 2.0 * 90.0_f32.min(w * 0.06), h * 0.76];
    let t = tiles([&texts[0], &texts[1]], 90.0 + 60.0 * n.s, room);
    let (tw, th) = (t.wide, t.wide * 1.42);
    let size = tw * SIZE;
    pen.stock(SIGNS, FACE, size);
    let sign = |c: &Cell| match c.face {
        Face::Sign(c) => Some(c),
        _ => None,
    };
    let signs = t.rows.iter().flat_map(|r| r.0.iter().filter_map(sign));
    pen.stock(&signs.collect::<String>(), FACE, size);
    let lines = texts.map(|w| match needs(&w) {
        true => pen.set(&w, FACE, size, LINE, Align::Left),
        false => Block::fit(Text::new(FACE, ""), size, LINE, Align::Left),
    });
    let e = n.c.smooth(0.1, 0.7) * leave(n, 4.5, 5.0);
    let Some(tone) =
        n.o.colour("colour")
            .filter(|_| !t.rows.is_empty() && e > 0.0)
    else {
        return;
    };
    let gap = GAP * (tw / 126.0).min(1.0);
    let high = t.rows.len() as f32 * (th + gap) - gap;
    let wide = t.columns as f32 * tw;
    let pad = 23.0 * (tw / 126.0).clamp(0.5, 1.0);
    let y = pen.page.stand(n.o.pick("place"), high + pad * 2.0);
    pen.alpha = e;
    let frame = about([w / 2.0, y], wide + pad * 2.0, high + pad * 2.0);
    pen.card(frame, pad + 3.0, FRAME, 1.0);
    let (x0, y0) = (w / 2.0 - wide / 2.0, y - high / 2.0);
    let late = 5.0_f32.min(12.0 / t.rows.len() as f32);
    for (j, (row, text)) in t.rows.iter().enumerate() {
        let (line, free) = (&lines[*text], t.columns - columns(row));
        let mut row = row.clone();
        let empty = std::iter::repeat_n(blank(0), free);
        match line.text.back {
            true => row.splice(0..0, empty).for_each(drop),
            false => row.extend(empty),
        }
        let mut i = 0;
        for cell in &row {
            // The first letters stop first, also when they stand at the right.
            let read = match line.text.back {
                true => t.columns - i - cell.wide,
                false => i,
            };
            let along = read as f32 * 1.3_f32.min(16.0 / t.columns as f32);
            let stop = 7 + (along + j as f32 * late + rnd(i, j as f32) * 4.0) as usize;
            let raw = ((n.c.t - 0.45) * 11.0).max(0.0);
            let k = (raw as usize).min(stop);
            let f = if k >= stop { 1.0 } else { raw.fract() };
            let at = |q: usize| match q >= stop {
                true => Shown::Own(&cell.face, line),
                false => Shown::Any(i * 7 + j, q),
            };
            let was = k.checked_sub(1).map_or(Shown::Nothing, at);
            let own = k >= stop && *text == 0;
            let tile = Tile {
                mid: [
                    x0 + (i as f32 + cell.wide as f32 / 2.0) * tw,
                    y0 + j as f32 * (th + gap) + th / 2.0,
                ],
                one: tw,
                columns: cell.wide,
                high: th,
                size,
                tone: if own { tone } else { PAPER },
            };
            tile.draw(pen, at(k), was, f);
            i += cell.wide;
        }
    }
}

#[derive(Clone, Copy)]
enum Shown<'a> {
    Nothing,
    // Any sign, always the same for the same two numbers.
    Any(usize, usize),
    Own(&'a Face, &'a Block),
}

struct Tile {
    mid: [f32; 2],
    // The width of one column, and how many of them it takes.
    one: f32,
    columns: usize,
    high: f32,
    size: f32,
    tone: Rgb,
}

impl Tile {
    // A board turns by its upper half falling down: first the old sign folds away, then the new one unfolds.
    fn draw(&self, pen: &mut Pen, now: Shown, was: Shown, f: f32) {
        self.half(pen, now, true, 1.0, 0.0);
        self.half(pen, if f < 1.0 { was } else { now }, false, 1.0, 0.0);
        if f < 0.5 {
            self.half(pen, was, true, 1.0 - f * 2.0, f);
        } else if f < 1.0 {
            self.half(pen, now, false, f * 2.0 - 1.0, 1.0 - f);
        }
    }

    fn face(&self, pen: &mut Pen, shown: Shown, [w, h]: [f32; 2]) {
        match shown {
            Shown::Nothing => {}
            Shown::Any(i, q) => {
                for c in 0..self.columns {
                    let x = (c as f32 - (self.columns - 1) as f32 / 2.0) * self.one;
                    pen.glyph(sign(i + c * 7, q), FACE, self.size, x, 0.0, self.tone);
                }
            }
            Shown::Own(Face::Sign(c), _) => pen.glyph(*c, FACE, self.size, 0.0, 0.0, self.tone),
            Shown::Own(Face::Letters(on), line) => {
                let ([x, y], [x0, x1]) = (line.mid(on), line.span(on.clone()));
                let [up, down] = line.reach(0.4);
                let k = (w * 1.9 / (x1 - x0)).min(h * 0.96 / up.max(down)).min(1.0);
                pen.scale(k, k);
                pen.some(line, on.clone(), -x, -y, FILL, self.tone);
            }
        }
    }

    fn half(&self, pen: &mut Pen, shown: Shown, top: bool, open: f32, dim: f32) {
        let (k, wide) = (self.one / 126.0, self.one * self.columns as f32);
        let (w, h, seam) = (wide / 2.0 - 3.0 * k, self.high / 2.0, 1.5 * k);
        let edges = if top { [-h, -seam] } else { [seam, h] };
        let all = [-w, -h, w, h];
        pen.apart(|pen| {
            pen.shift(self.mid[0], self.mid[1]);
            pen.scale(1.0, open);
            pen.within([-w, edges[0], w, edges[1]], 0.0);
            pen.fill(all, 10.0 * k, if top { UPPER } else { LOWER });
            pen.apart(|pen| self.face(pen, shown, [w, h]));
            if dim > 0.0 {
                pen.fill(all, 0.0, Paint::from(NIGHT).thin(dim));
            }
        });
    }
}
