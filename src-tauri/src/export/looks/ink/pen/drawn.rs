use super::paint::Paint;
use super::{Edge, Pen, FILL};
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::letters::fonts::drawn::drawn;

// A shape is kept like a letter that is so many ems large: fine enough for its corners, or coarse and with a
// wide edge for its shadow.
const FINE: f32 = 4.0;
const WIDE: f32 = 1.0;

impl Pen {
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
        let was = (self.at, self.unit, self.dust);
        self.dust = 0.0;
        self.shift(b[0], b[1]);
        self.finer(k);
        self.sole(glyph, em * k, 0.0, e, p);
        (self.at, self.unit, self.dust) = was;
    }
}
