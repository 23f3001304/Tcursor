use super::paint::Paint;
use super::{Edge, Pen, FILL};
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::letters::fonts::drawn::drawn;
use crate::export::looks::ink::letters::fonts::pictured::{pictured, sharp};
use crate::export::looks::ink::letters::fonts::Glyph;
use crate::shelf::Image;
use std::sync::Arc;

// A shape is kept like a letter that is so many ems large: fine enough for its corners, or coarse and with a
// wide edge for its shadow.
const FINE: f32 = 4.0;
const WIDE: f32 = 1.0;

impl Pen {
    // How much larger things get here than they are said to be.
    pub fn grows(&self) -> f32 {
        let m = &self.at;
        (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
    }

    // A whole picture over this box: left, top, width and height. `name` stands for what can be seen in it.
    pub fn image(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], alpha: f32) {
        self.lay(pictured(name, of), on, alpha);
    }

    // One that has as many pixels as it takes here.
    pub fn sharp(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], alpha: f32) {
        self.lay(sharp(name, of), on, alpha);
    }

    fn lay(&mut self, glyph: Glyph, [x, y, w, h]: [f32; 4], alpha: f32) {
        let k = self.grows().max(1e-4);
        if w <= 0.0 || h <= 0.0 || glyph.empty() {
            return;
        }
        let was = (self.at, self.dust);
        self.dust = 0.0;
        self.shift(x, y);
        // The grain follows the size on the page. A box of other proportions stretches the picture.
        let em = w / glyph.ink[2];
        self.scale(1.0 / k, h / (glyph.ink[3] * em) / k);
        self.sole(glyph, em * k, 0.0, FILL, Paint::from([1.0; 3]).thin(alpha));
        (self.at, self.dust) = was;
    }

    // An outline that is filled; it goes around holes the other way. A soft edge or one further out is for its
    // shadow or its light.
    pub fn shape(&mut self, lines: &[Vec<P2>], e: Edge, p: impl Into<Paint>) {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for [x, y] in lines.iter().flatten() {
            b = [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)];
        }
        let side = (b[2] - b[0]).max(b[3] - b[1]);
        if !side.is_finite() || side < 1e-3 {
            return;
        }
        let em = side / if e == FILL { FINE } else { WIDE };
        let on = |p: P2| [(p[0] - b[0]) / em, (p[1] - b[1]) / em];
        let mut edges = Vec::with_capacity(lines.iter().map(Vec::len).sum());
        for line in lines.iter().filter(|l| l.len() > 2) {
            edges.extend(line.windows(2).map(|w| [on(w[0]), on(w[1])]));
            let (first, last) = (on(line[0]), on(line[line.len() - 1]));
            if first != last {
                edges.push([last, first]);
            }
        }
        let (glyph, k) = (drawn(edges), self.grows().max(1e-4));
        // The grain follows the size on the page, not the one in the drawing's own units.
        let mut p = p.into();
        let into = |q: P2| [(q[0] - b[0]) * k, (q[1] - b[1]) * k];
        (p.from, p.to) = (into(p.from), into(p.to));
        let e = Edge {
            outer: e.outer * k,
            inner: e.inner * k,
            soft: e.soft * k,
        };
        let was = (self.at, self.dust);
        self.dust = 0.0;
        self.shift(b[0], b[1]);
        self.scale(1.0 / k, 1.0 / k);
        self.sole(glyph, em * k, 0.0, e, p);
        (self.at, self.dust) = was;
    }
}
