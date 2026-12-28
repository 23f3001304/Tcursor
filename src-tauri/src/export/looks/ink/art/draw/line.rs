use crate::edit::art::part::kinds::{Tip, Way};
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::places::Frame;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

const MOST_DASHES: usize = 500;
// A tip is this many times as long as its line is thick, and at least so many units.
const TIP: f32 = 4.2;
const LEAST_TIP: f32 = 12.0;

// All of these work on a sheet and in space.
pub fn long<const N: usize>(line: &[[f32; N]]) -> f32 {
    line.windows(2).map(|w| far(w[0], w[1])).sum()
}

fn far<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    let all = a.iter().zip(&b).map(|(a, b)| (a - b) * (a - b));
    all.sum::<f32>().sqrt()
}

fn on<const N: usize>(a: [f32; N], b: [f32; N], k: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

// The part of a line between two lengths of it.
pub fn between<const N: usize>(line: &[[f32; N]], from: f32, to: f32) -> Vec<[f32; N]> {
    let (mut out, mut at) = (Vec::new(), 0.0);
    for w in line.windows(2) {
        let own = far(w[0], w[1]);
        let there = |v: f32| on(w[0], w[1], ((v - at) / own.max(1e-6)).clamp(0.0, 1.0));
        if at + own >= from && at <= to {
            if out.is_empty() {
                out.push(there(from));
            }
            out.push(there(to));
        }
        at += own;
    }
    out
}

pub fn point<const N: usize>(line: &[[f32; N]], part: f32) -> [f32; N] {
    let all = long(line);
    let to = (part.clamp(0.0, 1.0) * all).max(1e-3);
    between(line, 0.0, to).last().copied().unwrap_or([0.0; N])
}

pub struct Stroke {
    pub wide: f32,
    pub dash: Option<[f32; 2]>,
    pub draw: f32,
    pub tips: [Tip; 2],
    pub paint: Paint,
}

fn tip(pen: &mut Pen, kind: Tip, line: &[P2], s: &Stroke) {
    let Some(&end) = line.last() else { return };
    let size = (s.wide * TIP).max(LEAST_TIP);
    match kind {
        Tip::None => {}
        Tip::Dot => pen.dot(end, size * 0.42, s.paint),
        Tip::Arrow => {
            let all = long(line);
            let was = between(line, 0.0, (all - size * 0.7).max(0.0));
            let was = was.last().copied().unwrap_or(line[0]);
            let d = far(was, end).max(1e-4);
            let (x, y) = ((end[0] - was[0]) / d, (end[1] - was[1]) / d);
            let arm = |k: f32| [end[0] - size * (x + k * y), end[1] - size * (y - k * x)];
            pen.line(&[arm(0.72), end, arm(-0.72)], s.wide, s.paint);
        }
    }
}

// Lines as far as they are drawn, each of them for itself, with their dashes and tips.
pub fn strokes(pen: &mut Pen, lines: &[Vec<P2>], s: &Stroke) {
    if s.wide <= 0.0 || s.draw <= 0.0 {
        return;
    }
    for line in lines.iter().filter(|l| l.len() > 1) {
        let all = long(line);
        let seen = match s.draw < 1.0 {
            true => between(line, 0.0, all * s.draw),
            false => line.clone(),
        };
        if seen.len() < 2 {
            continue;
        }
        match s.dash {
            None => pen.line(&seen, s.wide, s.paint),
            Some([on, off]) => {
                let each = (on + off).max(all / MOST_DASHES as f32);
                let mut at = 0.0;
                while at < all * s.draw {
                    let to = (at + on).min(all * s.draw);
                    pen.line(&between(&seen, at, to), s.wide, s.paint);
                    at += each;
                }
            }
        }
        tip(pen, s.tips[1], &seen, s);
        if s.tips[0] != Tip::None {
            let back: Vec<P2> = seen.iter().rev().copied().collect();
            tip(pen, s.tips[0], &back, s);
        }
    }
}

// The way from one box to another: out of the side that looks at the other one and into the side that looks
// back, with a little room at both ends.
pub fn link(a: Frame, b: Frame, way: Way, room: f32) -> Vec<P2> {
    let mid = |f: Frame| [f[0] + f[2] / 2.0, f[1] + f[3] / 2.0];
    let (m, n) = (mid(a), mid(b));
    let (dx, dy) = (n[0] - m[0], n[1] - m[1]);
    // The room between the boxes decides, not the way between their middles.
    let apart = [
        dx.abs() - (a[2] + b[2]) / 2.0,
        dy.abs() - (a[3] + b[3]) / 2.0,
    ];
    let across = apart[0] >= apart[1];
    let side = |f: Frame, m: P2, k: f32| match across {
        true => [m[0] + (f[2] / 2.0 + room) * dx.signum() * k, m[1]],
        false => [m[0], m[1] + (f[3] / 2.0 + room) * dy.signum() * k],
    };
    let (p, q) = (side(a, m, 1.0), side(b, n, -1.0));
    let half = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    let (c, d) = match across {
        true => ([half[0], p[1]], [half[0], q[1]]),
        false => ([p[0], half[1]], [q[0], half[1]]),
    };
    match way {
        Way::Straight => vec![p, q],
        Way::Curve => (0..=28)
            .map(|i| curve([p, c, d, q], i as f32 / 28.0))
            .collect(),
        Way::Corner => rounded(&[p, c, d, q], 18.0),
    }
}

fn curve<const N: usize>([a, b, c, d]: [[f32; N]; 4], t: f32) -> [f32; N] {
    let u = 1.0 - t;
    let (f, g, h, j) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    std::array::from_fn(|i| f * a[i] + g * b[i] + h * c[i] + j * d[i])
}

// How far the handles of a round corner reach to the corner itself: near enough to a circle.
const NEAR: f32 = 0.56;

// The same line with its corners rounded off.
pub fn rounded<const N: usize>(line: &[[f32; N]], by: f32) -> Vec<[f32; N]> {
    if by <= 0.0 || line.len() < 3 {
        return line.to_vec();
    }
    let mut out = vec![line[0]];
    for w in line.windows(3) {
        let [a, b, c] = [w[0], w[1], w[2]];
        let r = by.min(far(a, b) / 2.0).min(far(b, c) / 2.0);
        if r < 0.5 {
            out.push(b);
            continue;
        }
        let to = |p| on(b, p, r / far(b, p).max(1e-4));
        let (p, q) = (to(a), to(c));
        out.extend((0..=6).map(|i| {
            let t = i as f32 / 6.0;
            curve([p, on(p, b, NEAR), on(q, b, NEAR), q], t)
        }));
    }
    out.push(line[line.len() - 1]);
    out
}
