use super::Placed;
use crate::edit::words::marks::Shape;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::kit::rnd;
use crate::export::looks::ink::pen::paint::{on, Paint};
use crate::export::looks::ink::pen::Pen;
use std::f32::consts::{FRAC_PI_2, TAU};

const ROUND: usize = 72;

// The first part of a line, as long as that share of the whole.
fn cut(points: &[P2], part: f32) -> Vec<P2> {
    let far = |w: &[P2]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    let mut left = points.windows(2).map(far).sum::<f32>() * part;
    let mut out = vec![points[0]];
    for w in points.windows(2) {
        let long = far(w);
        if left < long {
            let k = left / long.max(1e-6);
            out.push([0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * k));
            break;
        }
        left -= long;
        out.push(w[1]);
    }
    out
}

fn ellipse([w, h]: P2, from: f32, round: f32, wobble: f32) -> Vec<P2> {
    let one = |i: usize| {
        let k = i as f32 / ROUND as f32;
        let a = from + k * round * TAU;
        // Where the line comes around again it lies a little beside its beginning.
        let r = 1.0 + wobble * ((a * 1.7 + 0.6).sin() * 0.5 + (k * round - 0.5) * 1.1);
        [a.cos() * w / 2.0 * r, a.sin() * h / 2.0 * r]
    };
    (0..=ROUND).map(one).collect()
}

// Around a box from the middle of its top, clockwise.
fn outline([w, h]: P2, round: f32) -> Vec<P2> {
    let r = round.min(w / 2.0).min(h / 2.0);
    let mut out = vec![[0.0, -h / 2.0]];
    let corners = [[1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]];
    for (n, [sx, sy]) in corners.into_iter().enumerate() {
        let mid = [sx * (w / 2.0 - r), sy * (h / 2.0 - r)];
        for i in 0..=8 {
            let a = FRAC_PI_2 * (n as f32 - 1.0 + i as f32 / 8.0);
            out.push([mid[0] + r * a.cos(), mid[1] + r * a.sin()]);
        }
    }
    out.push([0.0, -h / 2.0]);
    out
}

// The arrow of a mouse, one unit high, with its tip at 0, 0.
const HAND: [P2; 7] = [
    [0.0, 0.0],
    [0.0, 0.84],
    [0.19, 0.66],
    [0.31, 0.96],
    [0.45, 0.90],
    [0.33, 0.61],
    [0.59, 0.60],
];

impl Placed<'_> {
    pub(super) fn shape(&self, pen: &mut Pen, em: f32) {
        let ([w, h], rim, p) = (self.size, self.rim, Paint::from(self.tones[0]));
        let on_box = [-w / 2.0, -h / 2.0, w / 2.0, h / 2.0];
        let line = |pen: &mut Pen, points: &[P2]| {
            if rim > 0.0 && self.part > 0.0 {
                pen.line(&cut(points, self.part), rim, p);
            }
        };
        match self.mark.shape {
            Shape::Box | Shape::Ring => {
                let ring = self.mark.shape == Shape::Ring;
                let round = if ring { w.min(h) / 2.0 } else { self.round };
                if self.mark.shadow > 0.0 {
                    let k = (em / 90.0).clamp(0.3, 1.4);
                    let much = 0.5 * self.mark.shadow;
                    pen.shade(on_box, round, 20.0 * k, 12.0 * k, much);
                }
                let oval = ring && (w - h).abs() > 0.5;
                match rim > 0.0 {
                    true if oval => line(pen, &ellipse([w, h], -FRAC_PI_2, 1.0, 0.0)),
                    true if self.part < 1.0 => line(pen, &outline([w, h], round)),
                    true => pen.frame(on_box, round, rim, p),
                    false if oval => {
                        pen.scale(w.max(1e-3), h.max(1e-3));
                        pen.dot([0.0; 2], 0.5, p);
                    }
                    false => pen.fill(on_box, round, p),
                }
            }
            Shape::Line | Shape::Arrow => {
                let way = if self.back { -1.0 } else { 1.0 };
                let at = |i: usize| {
                    let k = i as f32 / 24.0;
                    [(k - 0.5) * w * way, -h * 4.0 * k * (1.0 - k)]
                };
                let all: Vec<P2> = (0..=24).map(at).collect();
                line(pen, &all);
                if self.mark.shape == Shape::Arrow {
                    self.head(pen, &cut(&all, self.part), p);
                }
            }
            Shape::Corners => {
                let long = w.min(h) * 0.24 * self.part;
                for [x, y] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
                    let at = [x * w / 2.0, y * h / 2.0];
                    let all = [[at[0] - x * long, at[1]], at, [at[0], at[1] - y * long]];
                    if long > 0.5 && rim > 0.0 {
                        pen.line(&all, rim, p);
                    }
                }
            }
            Shape::Cross => {
                let k = [self.part * 2.0, self.part * 2.0 - 1.0].map(|v| v.clamp(0.0, 1.0));
                for (k, way) in k.into_iter().zip([1.0, -1.0]).filter(|k| k.0 > 0.0) {
                    let from = [-w / 2.0, -h / 2.0 * way];
                    pen.line(&cut(&[from, from.map(|v| -v)], k), rim, p);
                }
            }
            Shape::Tick => {
                let all = [[-0.5, 0.06], [-0.14, 0.42], [0.5, -0.42]];
                line(pen, &all.map(|[x, y]| [x * w, y * h]));
            }
            Shape::Wave => {
                let many = (w / (h * 2.4).max(1.0)).round().max(1.0);
                let steps = (many as usize * 16).min(400);
                let at = |i: usize| {
                    let k = i as f32 / steps as f32;
                    [(k - 0.5) * w, -(k * many * TAU).sin() * h / 2.0]
                };
                line(pen, &(0..=steps).map(at).collect::<Vec<_>>());
            }
            Shape::Scribble => {
                let turn = -2.5 + rnd(self.bits.start + 1, 8.3) * 0.5;
                line(pen, &ellipse([w, h], turn, 1.16, 0.09));
            }
            Shape::Hand => self.hand(pen, h),
        }
    }

    // The head of an arrow at the end of its line, along its last piece.
    fn head(&self, pen: &mut Pen, line: &[P2], p: Paint) {
        let [.., a, b] = line else { return };
        let long = self.size[0].min(self.rim * 5.0) * self.part.min(0.2) * 5.0;
        let way = (b[1] - a[1]).atan2(b[0] - a[0]);
        if long < 0.5 || self.rim <= 0.0 {
            return;
        }
        let arm = |turn: f32| {
            let a = way + turn;
            [b[0] - long * a.cos(), b[1] - long * a.sin()]
        };
        pen.line(&[arm(0.62), *b, arm(-0.62)], self.rim, p);
    }

    fn hand(&self, pen: &mut Pen, high: f32) {
        let all = HAND.map(|p| p.map(|v| v * high));
        let around: Vec<P2> = all.iter().chain(&all[..2]).copied().collect();
        let [tone, edge] = self.tones;
        let edge = if edge == tone { on(tone) } else { edge };
        let (thin, thick) = (high * 0.035, high * 0.15);
        pen.apart(|pen| {
            pen.shift(0.0, high * 0.05);
            pen.line_shade(&around, thick, high * 0.12, 0.3);
        });
        pen.line(&around, thick, Paint::from(edge));
        for [a, b, c] in [[0, 1, 2], [0, 2, 5], [0, 5, 6], [2, 3, 4], [2, 4, 5]] {
            pen.corner([all[a], all[b], all[c]], Paint::from(tone));
        }
        let inside: Vec<P2> = [0, 2, 5, 0].map(|i| all[i]).to_vec();
        pen.line(&around, thin, Paint::from(tone));
        pen.line(&inside, thin, Paint::from(tone));
        pen.line(&[all[2], all[4]], thin, Paint::from(tone));
    }
}
