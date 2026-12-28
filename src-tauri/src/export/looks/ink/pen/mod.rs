mod drawn;
mod ink;
pub mod own;
pub mod page;
pub mod paint;
pub mod print;
pub mod shapes;
mod shots;
pub mod turn;
pub mod write;

use super::atlas::{Cell, Key};
use crate::edit::stand::Stand;
use crate::export::looks::solid::Window;
pub use ink::{Atlas, Ink, Pictures, Quad};
use own::Own;
use page::OPEN;
pub use page::{Clip, Page};
use paint::{colour_in_one, two_in_one, Paint};
use std::collections::HashMap;
use std::sync::Arc;
use turn::{after, flat, put, Turn, STILL};
use write::Emoji;

// How a shape is filled: from `inner` to `outer` units outside its edge, softened by `soft`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub outer: f32,
    pub inner: f32,
    pub soft: f32,
}

pub const FILL: Edge = Edge {
    outer: 0.0,
    inner: -1e6,
    soft: 0.0,
};

impl Edge {
    pub fn line(wide: f32) -> Edge {
        Edge {
            outer: wide / 2.0,
            inner: -wide / 2.0,
            soft: 0.0,
        }
    }

    pub fn soft(by: f32) -> Edge {
        Edge { soft: by, ..FILL }
    }
}

// Draws words and shapes as quads.
pub struct Pen {
    pub page: Page,
    pub at: Turn,
    pub alpha: f32,
    pub clip: Option<Clip>,
    pub emoji: Emoji,
    // How far letters are eaten away in grains, from 0 to 1.
    pub dust: f32,
    // How far from the edge of a letter something will be drawn, in ems. Large letters are kept again in
    // a grain that knows its surroundings that far; 0 is for looks that stay close to the edge.
    pub far: f32,
    // The texture letters are made of from here on, as the last two parts of a quad say it. And the shader
    // code that belongs to it.
    pub stuff: [[f32; 4]; 2],
    pub own: Option<Arc<Own>>,
    // Whom the next things belong to, for a page that is drawn twice, and how many of their own units are one of
    // the drawing's: letters and shapes are said as large as they get on the page.
    pub mark: u32,
    pub unit: f32,
    // Where the second time begins: the page as it is when the shutter opens, then as it is when it closes.
    pub again: Option<usize>,
    // For what is slow to draw and lies on both times. What of a box is on the page at either of them, in parts of the
    // box, and which pixels of it were drawn, by whom it belongs to. While it `scouts`, only the first is found out.
    pub scouts: bool,
    pub seen: HashMap<u32, [f32; 4]>,
    pub drawn: HashMap<u32, (Window, [usize; 2])>,
    quads: Vec<Quad>,
    marks: Vec<u32>,
    units: Vec<f32>,
    letters: Vec<(u32, Key)>,
    cells: HashMap<Key, Cell>,
}

impl Pen {
    pub fn new(page: Page) -> Pen {
        Pen {
            page,
            at: STILL,
            alpha: 1.0,
            clip: None,
            emoji: Emoji::Own,
            dust: 0.0,
            far: 0.0,
            stuff: [[0.0; 4]; 2],
            own: None,
            mark: 0,
            unit: 1.0,
            again: None,
            scouts: false,
            seen: HashMap::new(),
            drawn: HashMap::new(),
            quads: Vec::new(),
            marks: Vec::new(),
            units: Vec::new(),
            letters: Vec::new(),
            cells: HashMap::new(),
        }
    }

    // Draws with its own place, opacity, clip and way of emoji; they are as before when it is done.
    pub fn apart(&mut self, draw: impl FnOnce(&mut Pen)) {
        let was = (
            (self.at, self.unit),
            self.alpha,
            self.clip,
            self.emoji,
            self.dust,
            self.stuff,
            self.mark,
        );
        draw(self);
        (
            (self.at, self.unit),
            self.alpha,
            self.clip,
            self.emoji,
            self.dust,
            self.stuff,
            self.mark,
        ) = was;
    }

    // An empty page that stands as this one does, to find out what will be seen on it.
    pub fn scout(&self) -> Pen {
        Pen {
            at: self.at,
            alpha: self.alpha,
            mark: self.mark,
            unit: self.unit,
            scouts: true,
            ..Pen::new(self.page)
        }
    }

    // Everything from here on is moved, turned and sized around the middle of the page.
    pub fn stand(&mut self, s: &Stand) {
        let [w, h] = self.page.size;
        let mid = [w / 2.0, h / 2.0];
        self.shift(mid[0] + s.at[0] * w, mid[1] + s.at[1] * h);
        self.turn(s.turn.to_radians());
        self.scale(s.size, s.size);
        self.shift(-mid[0], -mid[1]);
    }

    // How many things are drawn so far.
    pub fn many(&self) -> usize {
        self.quads.len()
    }

    // The same for one of the two times.
    pub fn once(&self) -> usize {
        self.many() - self.again.unwrap_or(0)
    }

    // Part `nth` of whatever is being drawn, in its copy `i`.
    pub fn belongs(&mut self, nth: usize, i: usize) {
        let own = (nth as u32) << 12 | (i as u32 & 0xfff);
        self.mark = (self.mark ^ own.wrapping_add(1)).wrapping_mul(0x0100_0193);
    }

    pub fn shift(&mut self, x: f32, y: f32) {
        self.at = after(&self.at, &flat([1.0, 0.0, 0.0, 1.0, x, y]));
    }

    pub fn turn(&mut self, a: f32) {
        let (s, c) = a.sin_cos();
        self.at = after(&self.at, &flat([c, s, -s, c, 0.0, 0.0]));
    }

    pub fn scale(&mut self, x: f32, y: f32) {
        self.at = after(&self.at, &flat([x, 0.0, 0.0, y, 0.0, 0.0]));
    }

    // From here on `k` units are what one was, and everything stays as large as it is.
    pub fn finer(&mut self, k: f32) {
        self.scale(1.0 / k, 1.0 / k);
        self.unit *= k;
    }

    // Where a point of the current place lies on the page.
    pub fn onto(&self, at: [f32; 2]) -> [f32; 2] {
        put(&self.at, at)
    }

    // From here on only what lies in this box is drawn. It takes the place of an earlier one.
    pub fn within(&mut self, on: [f32; 4], round: f32) {
        self.clip = Some(Clip::of(&self.at, on, round));
    }

    // From here on only what lies in this box too is drawn. Boxes that lean against each other cannot both be
    // kept: then the earlier one stays and the answer is no.
    pub fn also(&mut self, on: [f32; 4], round: f32) -> bool {
        let Some(c) = self.clip else {
            self.within(on, round);
            return true;
        };
        let m = after(&c.to, &self.at);
        let leans = m[1].abs() + m[2].abs() > 1e-3 * (m[0].abs() + m[3].abs());
        if leans || m[6].abs() + m[7].abs() > 1e-7 || m[0] <= 0.0 || m[3] <= 0.0 {
            return false;
        }
        let [x, y] = [0, 1].map(|i| {
            let (k, e) = (m[i * 3], m[4 + i]);
            [(-c.half[i] - e) / k, (c.half[i] - e) / k]
        });
        let both = [
            on[0].max(x[0]),
            on[1].max(y[0]),
            on[2].min(x[1]),
            on[3].min(y[1]),
        ];
        self.within(both, if both == on { round } else { c.round / m[0] });
        true
    }

    fn quad(&mut self, kind: f32, at: [f32; 4], more: [f32; 4], round: f32, e: Edge, p: Paint) {
        let p = p.thin(self.alpha);
        let c = self.clip.unwrap_or(OPEN);
        let m = &self.at;
        let flat = (m[0] * m[3] - m[1] * m[2]).abs() < 1e-7;
        if flat || !p.seen() || c.half[0] <= 0.0 || c.half[1] <= 0.0 {
            return;
        }
        let g = p.along();
        self.marks.push(self.mark);
        self.units.push(self.unit);
        self.quads.push(Quad([
            [m[0], m[1], m[2], m[3]],
            [m[4], m[5], kind, 0.0],
            at,
            more,
            [round, e.outer, e.inner, e.soft],
            p.tones.map(colour_in_one),
            [
                two_in_one(p.alphas[0], p.alphas[1]),
                two_in_one(p.alphas[2], p.alphas[3]),
                p.at[0],
                p.at[1],
            ],
            [g[0], g[1], g[2], c.round],
            [c.to[0], c.to[1], c.to[2], c.to[3]],
            [c.to[4], c.to[5], c.half[0], c.half[1]],
            [m[6], m[7], c.to[6], c.to[7]],
            self.stuff[0],
            self.stuff[1],
        ]));
    }
}

#[cfg(test)]
#[path = "pen_tests.rs"]
mod tests;
