use crate::edit::art::view::Way;
use crate::export::looks::core::space::{mix, turn};
use crate::export::looks::ink::pen::turn::{after, flat, Turn};

// How far the eye is from the page, in its units.
const EYE: f32 = 1900.0;
// How soon a flight rises: more of it stays higher.
const RISE: f64 = 1.35;
// From here on, in widths of what is seen, the way there leads over what lies between.
const FAR: f32 = 1.6;
// Nearer than this share of the eye's distance something is beside the camera.
const NEAR: f32 = 0.08;

// What the camera sees: the point of the sheet in its middle, how wide a piece of it, and how it leans.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub mid: [f32; 2],
    pub wide: f32,
    pub turn: f32,
    pub tip: f32,
    pub flip: f32,
}

impl Shot {
    // From the sheet to the page, whose middle is at 0, 0. `z` is how far above the sheet something lies. The second
    // number is how near it is to the eye: 1 on the sheet, 0 at the eye.
    pub fn on(&self, page: f32, z: f32) -> Option<(Turn, f32)> {
        let k = page / self.wide.max(1e-3);
        let m = turn(self.tip, self.flip, 0.0);
        let at = |r: usize, c: usize| m[r][c] as f32;
        let back = -z * k;
        let near = 1.0 + at(2, 2) * back / EYE;
        if near < NEAR {
            return None;
        }
        let lean = [
            at(0, 0),
            at(1, 0),
            at(0, 1),
            at(1, 1),
            at(0, 2) * back,
            at(1, 2) * back,
            at(2, 0) / EYE,
            at(2, 1) / EYE,
        ]
        .map(|v| v / near);
        let (s, c) = self.turn.to_radians().sin_cos();
        let [x, y] = self.mid;
        let spun = flat([c * k, s * k, -s * k, c * k, 0.0, 0.0]);
        let to = after(&spun, &flat([1.0, 0.0, 0.0, 1.0, -x, -y]));
        Some((after(&lean, &to), near))
    }
}

// On the way from one shot to another. Coming closer goes through one point that stays where it is on the
// picture, and every moment comes closer by the same share.
fn straight(a: &Shot, b: &Shot, p: f32) -> ([f32; 2], f32) {
    let wide = a.wide * (b.wide / a.wide).powf(p);
    let q = match (b.wide / a.wide).ln().abs() > 2e-3 {
        true => (wide - a.wide) / (b.wide - a.wide),
        false => p,
    };
    ([0, 1].map(|i| mix(a.mid[i], b.mid[i], q)), wide)
}

// The smoothest flight between two places: it rises, travels and comes down, and what is seen moves by at one
// speed. After van Wijk and Nuij.
fn arc(a: &Shot, b: &Shot, p: f32) -> ([f32; 2], f32) {
    let way = [b.mid[0] - a.mid[0], b.mid[1] - a.mid[1]].map(|v| v as f64);
    let far = way[0].hypot(way[1]);
    let (w0, w1, r) = (a.wide as f64, b.wide as f64, RISE * RISE);
    if far < 1e-3 * w0.min(w1) {
        return straight(a, b, p);
    }
    let side = |w: f64, sign: f64| {
        let q = (w1 * w1 - w0 * w0 + sign * r * r * far * far) / (2.0 * w * r * far);
        -q.asinh()
    };
    let (from, to) = (side(w0, 1.0), side(w1, -1.0));
    let s = from + (to - from) * p as f64;
    let along = w0 / r * (from.cosh() * s.tanh() - from.sinh()) / far;
    let wide = w0 * from.cosh() / s.cosh();
    let mid = [0, 1].map(|i| a.mid[i] + (way[i] * along) as f32);
    (mid, wide as f32)
}

pub fn between(a: &Shot, b: &Shot, way: Way, p: f32) -> Shot {
    let far = (b.mid[0] - a.mid[0]).hypot(b.mid[1] - a.mid[1]) / a.wide.max(b.wide);
    let (mid, wide) = match way {
        Way::Arc => arc(a, b, p),
        Way::Auto if far > FAR => arc(a, b, p),
        _ => straight(a, b, p),
    };
    Shot {
        mid,
        wide,
        turn: mix(a.turn, b.turn, p),
        tip: mix(a.tip, b.tip, p),
        flip: mix(a.flip, b.flip, p),
    }
}

#[cfg(test)]
#[path = "way_tests.rs"]
mod tests;
