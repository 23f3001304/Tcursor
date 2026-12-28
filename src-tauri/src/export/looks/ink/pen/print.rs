use super::paint::{Paint, Rgb};
use super::shapes::{FILM, PRINT};
use super::{Edge, Pen};
use crate::export::looks::ink::letters::fonts::pictured::{pictured, sharp};
use crate::export::looks::ink::letters::fonts::Glyph;
use crate::shelf::Image;
use std::sync::Arc;

const WHITE: Rgb = [1.0; 3];
const BLACK: Rgb = [0.0; 3];

// How a picture is laid on the page. `shown` is the box in which it can be seen, with the radius of its corners;
// without one all of it is there as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Print {
    pub shown: Option<([f32; 4], f32)>,
    pub alpha: f32,
    // The light that falls on it: white leaves it as it is.
    pub light: Rgb,
    // What takes the place of its dark and its light parts, and how much.
    pub tint: [Rgb; 2],
    pub much: f32,
    // Out of focus, in units.
    pub soft: f32,
    // Like an old television, 0 to 1.
    pub tube: f32,
    // A picture of the recording with nothing around its object.
    pub alone: bool,
    // Of such a one only its shape, this much larger, in the colour of the light.
    pub back: Option<f32>,
}

impl Default for Print {
    fn default() -> Self {
        Print {
            shown: None,
            alpha: 1.0,
            light: WHITE,
            tint: [BLACK, WHITE],
            much: 0.0,
            soft: 0.0,
            tube: 0.0,
            alone: false,
            back: None,
        }
    }
}

impl Print {
    pub fn seen(alpha: f32) -> Print {
        Print {
            alpha,
            ..Print::default()
        }
    }

    fn paint(&self) -> Paint {
        let [dark, light] = self.tint;
        let tones = [dark, light, self.light, self.light];
        Paint {
            tones,
            ..Paint::from(WHITE)
        }
        .thin(self.alpha)
    }

    fn edge(&self, k: f32) -> Edge {
        Edge {
            outer: self.back.unwrap_or(self.much),
            inner: self.shown.map_or(0.0, |s| s.1) * k,
            soft: self.soft * k,
        }
    }
}

impl Pen {
    // How much larger things get here than they are said to be.
    pub fn grows(&self) -> f32 {
        let m = &self.at;
        (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
    }

    // A whole picture over this box: left, top, width and height. `name` stands for what can be seen in it.
    pub fn image(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], p: &Print) {
        self.lay(pictured(name, of), on, p);
    }

    // One that has as many pixels as it takes here.
    pub fn sharp(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], alpha: f32) {
        self.lay(sharp(name, of), on, &Print::seen(alpha));
    }

    fn lay(&mut self, glyph: Glyph, [x, y, w, h]: [f32; 4], p: &Print) {
        let k = self.grows().max(1e-4);
        if w <= 0.0 || h <= 0.0 || glyph.empty() {
            return;
        }
        let was = (self.at, self.unit, self.stuff);
        self.shift(x, y);
        // The grain follows the size on the page. A box of other proportions stretches the picture.
        let em = w / glyph.ink[2];
        let flat = h / (glyph.ink[3] * em);
        let high = flat / k;
        self.finer(k);
        self.scale(1.0, flat);
        let own = |[x0, y0, x1, y1]: [f32; 4]| {
            let on = |px: f32, py: f32| [(px - x) * k, (py - y) / high];
            let ([a, b], [c, d]) = (on(x0, y0), on(x1, y1));
            [a, b, c, d]
        };
        self.stuff = [
            [p.tube, 0.0, 0.0, 0.0],
            p.shown.map_or([0.0; 4], |s| own(s.0)),
        ];
        let (size, n) = (em * k, self.many());
        let key = self.keep(glyph, size * self.page.k, true);
        self.quad(
            PRINT,
            [0.0, 0.0, size, 0.0],
            [0.0; 4],
            0.0,
            p.edge(k),
            p.paint(),
        );
        if self.many() > n {
            self.letters.push((n as u32, key));
        }
        (self.at, self.unit, self.stuff) = was;
    }

    // One of the pictures of the recording, all of which would lie on this box.
    pub fn film(&mut self, nth: usize, [x, y, w, h]: [f32; 4], p: &Print) {
        let all = [x, y, x + w, y + h];
        let on = p.shown.map_or(all, |s| s.0);
        if w <= 0.0 || h <= 0.0 || on[2] <= on[0] || on[3] <= on[1] {
            return;
        }
        let (was, n) = (self.stuff, self.many());
        let is = |v: bool| if v { 1.0 } else { 0.0 };
        let kind = [p.tube, is(p.back.is_some()), is(p.alone), 0.0];
        self.stuff = [kind, on];
        self.quad(FILM, on, all, 0.0, p.edge(1.0), p.paint());
        if let Some(q) = self.quads.get_mut(n) {
            q.0[1][3] = nth as f32;
        }
        self.stuff = was;
    }
}
