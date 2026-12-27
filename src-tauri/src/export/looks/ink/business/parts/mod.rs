use crate::export::looks::core::space::{clamp01, mix, smooth, P2};
use crate::export::looks::ink::letters::block::Block;
use crate::export::looks::ink::pen::paint::{hex, on, Paint, Rgb};
use crate::export::looks::ink::pen::{Pen, FILL};

pub const QUIET: Rgb = hex(0x4a5872);

const ALL: [f32; 4] = [-1e5, -1e5, 1e5, 1e5];

// Whether texts that stand above each other are read from the right. The first one that has words decides, so
// that all of them begin on one side.
pub fn from_right(all: &[&Block]) -> bool {
    all.iter().find(|b| !b.empty()).is_some_and(|b| b.text.back)
}

// Lines that rise out of their own place, `p` from 0 to 1 for each of them.
pub fn up(pen: &mut Pen, b: &Block, at: P2, c: impl Into<Paint>, p: impl Fn(usize) -> f32) {
    inside(pen, b, at, c, p, ALL);
}

// The same on a card that is still growing: nothing shows beyond its edges.
pub fn inside(
    pen: &mut Pen,
    b: &Block,
    [x, y]: P2,
    c: impl Into<Paint>,
    p: impl Fn(usize) -> f32,
    card: [f32; 4],
) {
    let c = c.into();
    for (i, line) in b.lines.iter().enumerate() {
        let (p, z, y0) = (p(i), b.size, y + line.y);
        if p <= 0.0 {
            continue;
        }
        pen.apart(|pen| {
            pen.alpha *= (p * 2.5).min(1.0);
            if p < 1.0 || card != ALL {
                let x0 = x + line.x;
                let [up, down] = b.reach(0.72);
                let own = [x0 - 12.0, y0 - up, x0 + line.wide + 12.0, y0 + down];
                let [a, b, c, d] = card;
                pen.within(
                    [own[0].max(a), own[1].max(b), own[2].min(c), own[3].min(d)],
                    0.0,
                );
            }
            pen.some(b, line.spots.clone(), x, y + (1.0 - p) * z * 1.3, FILL, c);
        });
    }
}

// A tick in a filled circle; the tick is drawn after the circle has come.
pub fn tick(pen: &mut Pen, [x, y]: P2, r: f32, p: f32, c: Rgb) {
    if p <= 0.0 {
        return;
    }
    let q = smooth(p, 0.4, 1.0);
    let (a, b) = ((q * 2.5).min(1.0), clamp01((q - 0.4) / 0.6));
    pen.apart(|pen| {
        pen.alpha *= (p * 2.0).min(1.0);
        pen.shift(x, y);
        pen.scale(mix(0.6, 1.0, p), mix(0.6, 1.0, p));
        pen.dot([0.0, 0.0], r, c);
        let from = [-r * 0.38, r * 0.02];
        let mut points = vec![from, [from[0] + r * 0.28 * a, from[1] + r * 0.28 * a]];
        if b > 0.0 {
            points.push([mix(-r * 0.1, r * 0.42, b), mix(r * 0.3, -r * 0.3, b)]);
        }
        if q > 0.0 {
            pen.line(&points, r * 0.2, on(c));
        }
    });
}
