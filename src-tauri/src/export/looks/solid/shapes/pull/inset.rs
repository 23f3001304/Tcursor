use super::line::{Body, P2};
use rayon::prelude::*;

// The outline runs on smoothly over a corner that turns less than this.
const SMOOTH: f32 = 0.62;
// The longest way of a corner inwards, in depths of the round edge.
const LONGEST: f32 = 4.0;

// An outline and the line where its round edge ends. `ways` are the ways the surface looks before
// and after each corner, `depth` how deep the edge goes there.
pub struct Rim {
    pub outer: Vec<P2>,
    pub inner: Vec<P2>,
    pub ways: Vec<[P2; 2]>,
    pub depth: Vec<f32>,
}

struct Edges {
    all: Vec<[P2; 2]>,
}

impl Edges {
    // How far a point is from the nearest edge, as soon as that is below `enough` anything below
    // it.
    fn far(&self, p: P2, enough: f32) -> f32 {
        let mut best = f32::MAX;
        for [a, b] in &self.all {
            let (d, e) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let long = d[0] * d[0] + d[1] * d[1];
            let t = ((d[0] * e[0] + d[1] * e[1]) / long.max(1e-20)).clamp(0.0, 1.0);
            let off = [e[0] - d[0] * t, e[1] - d[1] * t];
            best = best.min(off[0] * off[0] + off[1] * off[1]);
            if best < enough * enough {
                break;
            }
        }
        best.sqrt()
    }
}

fn unit(a: P2) -> P2 {
    let l = a[0].hypot(a[1]).max(1e-12);
    [a[0] / l, a[1] / l]
}

// How deep the round edge can go at a corner before it meets the one from the other side.
fn fitting(edges: &Edges, p: P2, inward: P2, long: f32, round: f32) -> f32 {
    let clear = |d: f32| {
        let q = [p[0] + inward[0] * long * d, p[1] + inward[1] * long * d];
        edges.far(q, d * 0.96) >= d * 0.96
    };
    if clear(round) {
        return round;
    }
    let (mut lo, mut hi) = (0.0, round);
    for _ in 0..10 {
        let mid = (lo + hi) / 2.0;
        if clear(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo * 0.92
}

pub fn inset(b: &Body, round: f32) -> Vec<Rim> {
    let pieces = |l: &Vec<P2>| {
        (0..l.len())
            .map(|i| [l[i], l[(i + 1) % l.len()]])
            .collect::<Vec<_>>()
    };
    let edges = Edges {
        all: b.loops.iter().flat_map(pieces).collect(),
    };
    b.loops.iter().map(|l| rim(&edges, l, round)).collect()
}

fn rim(edges: &Edges, l: &[P2], round: f32) -> Rim {
    let n = l.len();
    let out = |i: usize| {
        let (a, b) = (l[i % n], l[(i + 1) % n]);
        unit([b[1] - a[1], a[0] - b[0]])
    };
    let all: Vec<(P2, [P2; 2], f32)> = (0..n)
        .into_par_iter()
        .map(|i| {
            let (u, w) = (out(i + n - 1), out(i));
            let turn = (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1]);
            let half = unit([u[0] + w[0], u[1] + w[1]]);
            let long = 1.0 / (turn / 2.0).cos().abs().max(1.0 / LONGEST);
            let inward = [-half[0], -half[1]];
            let d = match round > 1e-7 {
                true => fitting(edges, l[i], inward, long, round),
                false => 0.0,
            };
            let ways = if turn.abs() < SMOOTH {
                [half; 2]
            } else {
                [u, w]
            };
            let q = [
                l[i][0] + inward[0] * long * d,
                l[i][1] + inward[1] * long * d,
            ];
            (q, ways, d)
        })
        .collect();
    Rim {
        outer: l.to_vec(),
        inner: all.iter().map(|a| a.0).collect(),
        ways: all.iter().map(|a| a.1).collect(),
        depth: all.iter().map(|a| a.2).collect(),
    }
}
