use super::paint::{Paint, Rgb, NIGHT};
use super::{Edge, Pen, FILL};
use crate::export::looks::core::space::P2;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) const BOX: f32 = 0.0;
pub(super) const LETTER: f32 = 1.0;
const ARC: f32 = 2.0;
const LINE: f32 = 3.0;
const UNDER: f32 = 4.0;
const CORNER: f32 = 5.0;
pub(super) const PICTURE: f32 = 6.0;
pub(super) const FILM: f32 = 7.0;
pub(super) const PRINT: f32 = 8.0;
const PAPER: f32 = 9.0;
const STRIP: f32 = 10.0;
// Two edges that meet are kept this far apart, so that the way across from one to the other is known.
const APART: f32 = 0.01;

// x, y, width and height as the four edges of a box.
pub fn sized(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    [x, y, x + w, y + h]
}

pub fn about([x, y]: P2, w: f32, h: f32) -> [f32; 4] {
    sized(x - w / 2.0, y - h / 2.0, w, h)
}

impl Pen {
    pub fn boxed(&mut self, at: [f32; 4], round: f32, e: Edge, p: Paint) {
        let (w, h) = (at[2] - at[0], at[3] - at[1]);
        if w > 0.0 && h > 0.0 {
            let round = round.clamp(0.0, w.min(h) / 2.0);
            self.quad(BOX, at, [0.0; 4], round, e, p);
        }
    }

    pub fn fill(&mut self, at: [f32; 4], round: f32, p: impl Into<Paint>) {
        self.boxed(at, round, FILL, p.into());
    }

    pub fn frame(&mut self, at: [f32; 4], round: f32, wide: f32, p: impl Into<Paint>) {
        self.boxed(at, round, Edge::line(wide), p.into());
    }

    // A box full of dots or lines, `form` as `ink.wgsl` counts them: one in every `gap` units, the first one half a
    // gap from its corner.
    pub fn paper(&mut self, at: [f32; 4], form: f32, [gap, wide]: [f32; 2], p: Paint) {
        self.quad(PAPER, at, [form, gap, wide, 0.0], 0.0, FILL, p);
    }

    // What a shadow is still worth while its card fades: it goes first, or it would show through the card.
    pub fn darkness(&self) -> f32 {
        self.alpha * self.alpha
    }

    pub fn shade(
        &mut self,
        [x0, y0, x1, y1]: [f32; 4],
        round: f32,
        by: f32,
        down: f32,
        alpha: f32,
    ) {
        let at = [x0, y0 + down, x1, y1 + down];
        self.boxed(
            at,
            round,
            Edge::soft(by),
            Paint::from(NIGHT).thin(alpha * self.darkness()),
        );
    }

    // A card: a filled box over its soft shadow. `lift` is how strong the shadow is.
    pub fn card(&mut self, at: [f32; 4], round: f32, c: Rgb, lift: f32) {
        self.shade(at, round, 24.0, 18.0, 0.34 * lift);
        self.fill(at, round, c);
    }

    pub fn dot(&mut self, at: P2, r: f32, p: impl Into<Paint>) {
        self.fill(about(at, r * 2.0, r * 2.0), r, p);
    }

    pub fn ring(&mut self, at: P2, r: f32, wide: f32, p: impl Into<Paint>) {
        self.frame(about(at, r * 2.0, r * 2.0), r, wide, p);
    }

    // A part of a ring with round ends, clockwise from the top; `part` is 0 to 1.
    pub fn arc(&mut self, [x, y]: P2, r: f32, part: f32, wide: f32, p: impl Into<Paint>) {
        let half = part.clamp(0.0, 1.0) * TAU / 2.0;
        if half >= TAU / 2.0 - 1e-3 {
            return self.ring([x, y], r, wide, p);
        }
        if half > 0.0 {
            let (s, c) = (half - FRAC_PI_2).sin_cos();
            let at = [x, y, r, half];
            self.quad(ARC, at, [c, s, 0.0, 0.0], 0.0, Edge::line(wide), p.into());
        }
    }

    // A line through these points with round ends. INVARIANT: neighbouring pieces share one border, square
    // to the bend, and each draws only its own side of it: a see-through line has no darker joints.
    fn pieces(&mut self, points: &[P2], e: Edge, p: Paint) {
        let points: Vec<P2> = dedup(points);
        if let [one] = points[..] {
            self.dot(one, e.outer, p);
            return;
        }
        let ways: Vec<P2> = points.windows(2).map(|w| way(w[0], w[1])).collect();
        let border = |i: usize| match (i.checked_sub(1).map(|j| ways[j]), ways.get(i)) {
            (Some(a), Some(b)) => way([0.0; 2], [a[0] + b[0], a[1] + b[1]]),
            _ => [0.0; 2],
        };
        for (i, w) in points.windows(2).enumerate() {
            let (a, b) = (border(i), border(i + 1));
            let at = [w[0][0], w[0][1], w[1][0], w[1][1]];
            self.quad(LINE, at, [a[0], a[1], b[0], b[1]], 0.0, e, p);
        }
    }

    pub fn line(&mut self, points: &[P2], wide: f32, p: impl Into<Paint>) {
        self.pieces(points, Edge::line(wide), p.into());
    }

    pub fn line_shade(&mut self, points: &[P2], wide: f32, by: f32, alpha: f32) {
        let e = Edge {
            soft: by,
            ..Edge::line(wide)
        };
        self.pieces(points, e, Paint::from(NIGHT).thin(alpha * self.darkness()));
    }

    // What lies between a line and the ground.
    pub fn under(&mut self, points: &[P2], ground: f32, p: impl Into<Paint>) {
        let p = p.into();
        for w in points.windows(2).filter(|w| w[1][0] > w[0][0]) {
            let at = [w[0][0], w[0][1], w[1][0], w[1][1]];
            self.quad(UNDER, at, [ground, 0.0, 0.0, 0.0], 0.0, FILL, p);
        }
    }

    // What lies between two edges, whose points lie across from each other. INVARIANT: neighbouring pieces share the way
    // across, and each draws only its own side of it. Only the first and the last one end softly.
    pub fn strip(&mut self, one: &[P2], two: &[P2], p: impl Into<Paint>) {
        let (p, last) = (p.into(), one.len().min(two.len()).saturating_sub(1));
        let across = |i: usize| {
            let (a, mut b) = (one[i], two[i]);
            if (a[0] - b[0]).hypot(a[1] - b[1]) < APART {
                let on = way(one[i.saturating_sub(1)], one[(i + 1).min(last)]);
                b = [a[0] - on[1] * APART, a[1] + on[0] * APART];
            }
            [a, b]
        };
        for i in 0..last {
            let ([a, c], [b, d]) = (across(i), across(i + 1));
            let ends = (i == 0) as u8 as f32 + 2.0 * (i + 1 == last) as u8 as f32;
            let at = [a[0], a[1], b[0], b[1]];
            self.quad(STRIP, at, [c[0], c[1], d[0], d[1]], ends, FILL, p);
        }
    }

    pub fn corner(&mut self, [a, b, c]: [P2; 3], p: impl Into<Paint>) {
        let at = [a[0], a[1], b[0], b[1]];
        self.quad(CORNER, at, [c[0], c[1], 0.0, 0.0], 0.0, FILL, p.into());
    }
}

fn way(a: P2, b: P2) -> P2 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]).max(1e-9);
    [d[0] / long, d[1] / long]
}

fn dedup(points: &[P2]) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::with_capacity(points.len());
    for &p in points {
        let far = |q: &P2| (q[0] - p[0]).abs() + (q[1] - p[1]).abs() > 1e-3;
        if out.last().is_none_or(far) {
            out.push(p);
        }
    }
    out
}
