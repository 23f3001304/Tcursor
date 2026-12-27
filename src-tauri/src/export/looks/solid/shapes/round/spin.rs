use super::super::super::scene::Mesh;
use std::f32::consts::{PI, TAU};

type P2 = [f32; 2];

const STEPS: usize = 7;

// A point of the line that is turned around the axis, and the way its surface looks. Two knots at
// one place that look in different ways are a sharp edge.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub at: P2,
    pub way: P2,
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn far(a: P2) -> f32 {
    a[0].hypot(a[1])
}

// The outside lies to the right of a line that goes up.
fn beside(a: P2, b: P2) -> P2 {
    let d = sub(b, a);
    let l = far(d).max(1e-12);
    [d[1] / l, -d[0] / l]
}

// The body that a line makes when it goes around the upright axis. `closed` lines come back to
// their start.
pub fn spin(line: &[Knot], around: usize, closed: bool) -> Mesh {
    let mut m = Mesh::default();
    if line.len() < 2 {
        return m;
    }
    let mut line = line.to_vec();
    if closed && far(sub(line[0].at, line[line.len() - 1].at)) > 1e-9 {
        line.push(line[0]);
    }
    let (first, last) = (line[0].at, line[line.len() - 1].at);
    m.closed = closed || (first[0] < 1e-9 && last[0] < 1e-9);
    let long: Vec<f32> = line
        .windows(2)
        .scan(0.0, |all, w| {
            *all += far(sub(w[1].at, w[0].at));
            Some(*all)
        })
        .collect();
    let whole = long.last().copied().unwrap_or(1.0).max(1e-9);
    for (i, k) in line.iter().enumerate() {
        let v = if i == 0 { 0.0 } else { long[i - 1] / whole };
        for j in 0..=around {
            // The last column lies exactly on the first.
            let (s, c) = ((j % around) as f32 / around as f32 * TAU - PI).sin_cos();
            m.points.push([k.at[0] * s, k.at[1], k.at[0] * c]);
            m.normals.push([k.way[0] * s, k.way[1], k.way[0] * c]);
            m.uv.push([j as f32 / around as f32, 1.0 - v]);
        }
    }
    let n = around as u32 + 1;
    for (i, w) in line.windows(2).enumerate() {
        if far(sub(w[1].at, w[0].at)) < 1e-9 {
            continue;
        }
        for j in 0..around as u32 {
            let a = i as u32 * n + j;
            let (b, c, d) = (a + 1, a + n + 1, a + n);
            if w[0].at[0] > 1e-9 {
                m.faces.push([a, b, c]);
            }
            if w[1].at[0] > 1e-9 {
                m.faces.push([a, c, d]);
            }
        }
    }
    m
}

// Straight pieces with their corners made round. The two ends of an open line stay as they are.
pub fn rounded(line: &[P2], round: f32, closed: bool) -> Vec<Knot> {
    let mut points = line.to_vec();
    points.dedup_by(|a, b| far(sub(*a, *b)) < 1e-7);
    let n = points.len();
    let mut out: Vec<Knot> = vec![];
    if n < 2 {
        return out;
    }
    for i in 0..n {
        let p = points[i];
        if !closed && (i == 0 || i == n - 1) {
            let way = if i == 0 {
                beside(p, points[1])
            } else {
                beside(points[n - 2], p)
            };
            out.push(Knot { at: p, way });
            continue;
        }
        let (a, b) = (points[(i + n - 1) % n], points[(i + 1) % n]);
        let (u, w) = (beside(a, p), beside(p, b));
        let turn = (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1]);
        let free = |other: P2, end: bool| far(sub(other, p)) * if end { 1.0 } else { 0.5 };
        let room = free(a, !closed && i == 1).min(free(b, !closed && i == n - 2));
        let cut = (round * (turn.abs() / 2.0).tan()).min(room);
        let r = cut / (turn.abs() / 2.0).tan().max(1e-6);
        if cut < 1e-6 || turn.abs() < 0.02 {
            out.extend([u, w].map(|way| Knot { at: p, way }));
            continue;
        }
        let side = turn.signum();
        // `u` turned a quarter to the left is the way the line goes.
        let start = [p[0] + u[1] * cut, p[1] - u[0] * cut];
        let middle = [start[0] - u[0] * r * side, start[1] - u[1] * r * side];
        for k in 0..=STEPS {
            let (s, c) = (turn * k as f32 / STEPS as f32).sin_cos();
            let way = [u[0] * c - u[1] * s, u[0] * s + u[1] * c];
            let at = [middle[0] + way[0] * r * side, middle[1] + way[1] * r * side];
            out.push(Knot { at, way });
        }
    }
    out
}

// A curve through the points.
pub fn curved(line: &[P2]) -> Vec<Knot> {
    let mut points = line.to_vec();
    points.dedup_by(|a, b| far(sub(*a, *b)) < 1e-7);
    if points.len() < 3 {
        return rounded(&points, 0.0, false);
    }
    let three: Vec<[f32; 3]> = points.iter().map(|p| [p[0], p[1], 0.0]).collect();
    let fine: Vec<P2> = super::along::through(&three, false)
        .iter()
        .map(|p| [p[0].max(0.0), p[1]])
        .collect();
    let n = fine.len();
    (0..n)
        .map(|i| Knot {
            at: fine[i],
            way: beside(fine[i.saturating_sub(1)], fine[(i + 1).min(n - 1)]),
        })
        .collect()
}
