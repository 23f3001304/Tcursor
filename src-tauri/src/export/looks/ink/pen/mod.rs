pub mod own;
pub mod paint;
pub mod shapes;
pub mod turn;
pub mod write;

use super::atlas::{sheet, Cell, Key};
use crate::edit::stand::Stand;
use crate::export::looks::core::space::Mat;
use bytemuck::{Pod, Zeroable};
use own::Own;
use paint::{colour_in_one, two_in_one, Paint};
use std::collections::HashMap;
use std::sync::Arc;
use turn::{after, flat, put, undo, Turn, STILL};
use write::Emoji;

// One drawn thing for the graphics card, as `ink.wgsl` reads it: thirteen vec4 per instance. The
// last two are for letters with a texture of their own.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Quad(pub [[f32; 4]; 13]);

// Emoji with their colours: RGBA, the opacity in the colours. Empty when there are none.
#[derive(Default)]
pub struct Pictures {
    pub size: (u32, u32),
    pub data: Vec<u8>,
}

// The letters as a distance field, one byte per texel. Two atlases with one id are the same.
pub struct Atlas {
    pub id: u32,
    pub size: (u32, u32),
    pub data: Vec<u8>,
    pub pictures: Pictures,
}

impl Atlas {
    pub fn bytes(&self) -> usize {
        self.data.len() + self.pictures.data.len()
    }
}

// The sheet that words are drawn on. It is 1080 high, or 1080 wide when the video is upright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub size: [f32; 2],
    pub k: f32,
    // From window units to the page, for what points at something in the window.
    pub on_window: Mat,
}

impl Page {
    pub fn of(out: [f32; 2], on_window: Mat) -> Page {
        let k = out[0].min(out[1]) / 1080.0;
        Page {
            size: [out[0] / k, out[1] / k],
            k,
            on_window,
        }
    }
}

pub struct Ink {
    pub quads: Vec<Quad>,
    pub atlas: Arc<Atlas>,
    pub own: Option<Arc<Own>>,
}

// Only what lies in this rounded box is drawn. `to` leads from the page into the box, with 0, 0 in its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub to: Turn,
    pub half: [f32; 2],
    pub round: f32,
}

impl Clip {
    pub fn of(at: &Turn, [x0, y0, x1, y1]: [f32; 4], round: f32) -> Clip {
        let mid = flat([1.0, 0.0, 0.0, 1.0, (x0 + x1) / 2.0, (y0 + y1) / 2.0]);
        Clip {
            to: undo(&after(at, &mid)),
            half: [(x1 - x0).max(0.0) / 2.0, (y1 - y0).max(0.0) / 2.0],
            round,
        }
    }
}

const OPEN: Clip = Clip {
    to: STILL,
    half: [1e6, 1e6],
    round: 0.0,
};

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
    quads: Vec<Quad>,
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
            quads: Vec::new(),
            letters: Vec::new(),
            cells: HashMap::new(),
        }
    }

    // Letters get their place in the atlas here, when all of them are known.
    pub fn done(mut self) -> Ink {
        if self.quads.is_empty() {
            let atlas = Atlas {
                id: 0,
                size: (1, 1),
                data: vec![0],
                pictures: Pictures::default(),
            };
            return Ink {
                quads: self.quads,
                atlas: Arc::new(atlas),
                own: self.own,
            };
        }
        let sheet = sheet(&self.cells);
        for (quad, key) in self.letters {
            let q = &mut self.quads[quad as usize].0;
            let Some(p) = sheet.at.get(&key) else {
                q[5..7].fill([0.0; 4]);
                continue;
            };
            let [x, y, size, _] = q[2];
            let f = p.frame.map(|v| v * size);
            q[2] = [x + f[0], y + f[1], x + f[2], y + f[3]];
            q[3] = p.on;
            q[1][3] = 2.0 * p.reach * size;
        }
        Ink {
            quads: self.quads,
            atlas: sheet.atlas.clone(),
            own: self.own,
        }
    }

    // Draws with its own place, opacity, clip and way of emoji; they are as before when it is done.
    pub fn apart(&mut self, draw: impl FnOnce(&mut Pen)) {
        let was = (
            self.at, self.alpha, self.clip, self.emoji, self.dust, self.stuff,
        );
        draw(self);
        (
            self.at, self.alpha, self.clip, self.emoji, self.dust, self.stuff,
        ) = was;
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

    // Where a point of the current place lies on the page.
    pub fn onto(&self, at: [f32; 2]) -> [f32; 2] {
        put(&self.at, at)
    }

    // From here on only what lies in this box is drawn. It takes the place of an earlier one.
    pub fn within(&mut self, on: [f32; 4], round: f32) {
        self.clip = Some(Clip::of(&self.at, on, round));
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
