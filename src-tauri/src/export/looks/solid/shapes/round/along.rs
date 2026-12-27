use super::super::super::place::{add, by, cross, dot, long, sub, unit, P3};
use super::super::super::scene::Mesh;
use super::super::kept::{kept, sound};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const AROUND: usize = 24;
const STEPS: usize = 16;
const END: usize = 6;

// A smooth curve through the points, evenly fine. It does not swing out between points far apart.
pub fn through(points: &[P3], closed: bool) -> Vec<P3> {
    let n = points.len();
    let at = |i: i64| match closed {
        true => points[i.rem_euclid(n as i64) as usize],
        false if i < 0 => sub(by(points[0], 2.0), points[1]),
        false if i >= n as i64 => sub(by(points[n - 1], 2.0), points[n - 2]),
        false => points[i as usize],
    };
    let mut out = vec![];
    for i in 0..if closed { n } else { n - 1 } as i64 {
        let p = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let gap = |a: P3, b: P3| long(sub(b, a)).sqrt().max(1e-6);
        let (d0, d1, d2) = (gap(p[0], p[1]), gap(p[1], p[2]), gap(p[2], p[3]));
        let lean = |a: P3, b: P3, c: P3, before: f32, after: f32| {
            let whole = before + after;
            [0, 1, 2]
                .map(|k| (b[k] - a[k]) / before - (c[k] - a[k]) / whole + (c[k] - b[k]) / after)
        };
        let (mut m1, mut m2) = (
            by(lean(p[0], p[1], p[2], d0, d1), d1),
            by(lean(p[1], p[2], p[3], d1, d2), d1),
        );
        // An end bends on as the piece next to it does, so that three points make an arc.
        let way = by(sub(p[2], p[1]), 2.0);
        if !closed && n > 2 && i == 0 {
            m1 = sub(way, m2);
        }
        if !closed && n > 2 && i == n as i64 - 2 {
            m2 = sub(way, m1);
        }
        for s in 0..STEPS {
            let t = s as f32 / STEPS as f32;
            let (t2, t3) = (t * t, t * t * t);
            let k = [
                2.0 * t3 - 3.0 * t2 + 1.0,
                t3 - 2.0 * t2 + t,
                3.0 * t2 - 2.0 * t3,
                t3 - t2,
            ];
            out.push(
                [0, 1, 2].map(|i| p[1][i] * k[0] + m1[i] * k[1] + p[2][i] * k[2] + m2[i] * k[3]),
            );
        }
    }
    if !closed {
        out.push(points[n - 1]);
    }
    out
}

// A round tube along a curve through the points, for cables, arrows and arms. `thick` is its radius
// at the start and at the end. Open ends are round, a closed one comes back to its start.
pub fn tube_along(points: &[P3], thick: [f32; 2], closed: bool) -> Arc<Mesh> {
    along(points, thick, closed, true)
}

// The same along straight pieces from point to point, for lines that are fine enough already.
pub fn pipe(points: &[P3], radius: f32, closed: bool) -> Arc<Mesh> {
    along(points, [radius; 2], closed, false)
}

fn along(points: &[P3], thick: [f32; 2], closed: bool, smooth: bool) -> Arc<Mesh> {
    let mut line: Vec<P3> = points
        .iter()
        .filter(|p| p.iter().all(|v| v.is_finite() && v.abs() < 1e4))
        .take(2048)
        .copied()
        .collect();
    line.dedup_by(|a, b| long(sub(*a, *b)) < 1e-6);
    if closed && line.len() > 1 && long(sub(line[0], line[line.len() - 1])) < 1e-6 {
        line.pop();
    }
    let thick = thick.map(sound);
    let closed = closed && line.len() > 2;
    let mut key: Vec<f32> = line.iter().flatten().copied().collect();
    key.extend([thick[0], thick[1], closed as u8 as f32, smooth as u8 as f32]);
    kept(8, &key, || match line.len() {
        0 | 1 => Mesh::default(),
        _ if smooth => made(&through(&line, closed), thick, closed),
        _ => made(&line, thick, closed),
    })
}

struct Ring {
    at: P3,
    side: P3,
    over: P3,
    way: P3,
    r: f32,
    // How much the surface leans to the end of the tube.
    lean: f32,
}

fn made(line: &[P3], thick: [f32; 2], closed: bool) -> Mesh {
    let n = line.len();
    let way = |i: usize| match closed {
        true => unit(sub(line[(i + 1) % n], line[(i + n - 1) % n])),
        false => unit(sub(line[(i + 1).min(n - 1)], line[i.saturating_sub(1)])),
    };
    let first = way(0);
    let flat = if first[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let mut side = unit(cross(flat, first));
    let mut rings: Vec<Ring> = vec![];
    for (i, at) in line.iter().enumerate() {
        let w = way(i);
        // The side is carried on from ring to ring, so the tube never twists.
        side = unit(sub(side, by(w, dot(side, w))));
        let t = i as f32 / (n - 1).max(1) as f32;
        rings.push(Ring {
            at: *at,
            side,
            over: cross(w, side),
            way: w,
            r: thick[0] + (thick[1] - thick[0]) * t,
            lean: 0.0,
        });
    }
    if closed {
        close(&mut rings);
    } else {
        rings = ended(rings);
    }
    surface(&rings)
}

// The turn that is left over after the whole way is shared out between all rings.
fn close(rings: &mut Vec<Ring>) {
    let n = rings.len();
    let (first, last) = (&rings[0], &rings[n - 1]);
    let side = unit(sub(last.side, by(first.way, dot(last.side, first.way))));
    let left = dot(side, first.over).atan2(dot(side, first.side));
    for (i, r) in rings.iter_mut().enumerate() {
        let (s, c) = (-left * i as f32 / n as f32).sin_cos();
        let (a, b) = (r.side, r.over);
        r.side = add(by(a, c), by(b, s));
        r.over = add(by(b, c), by(a, -s));
    }
    let f = &rings[0];
    let again = Ring { ..*f };
    rings.push(again);
}

fn ended(rings: Vec<Ring>) -> Vec<Ring> {
    let cap = |r: &Ring, way: f32| -> Vec<Ring> {
        (1..=END)
            .map(|i| {
                let (s, c) = (i as f32 / END as f32 * FRAC_PI_2).sin_cos();
                Ring {
                    at: add(r.at, by(r.way, r.r * s * way)),
                    r: if i == END { 0.0 } else { r.r * c },
                    lean: s * way,
                    ..*r
                }
            })
            .collect()
    };
    let mut out = cap(&rings[0], -1.0);
    out.reverse();
    let end = cap(&rings[rings.len() - 1], 1.0);
    out.extend(rings);
    out.extend(end);
    out
}

fn surface(rings: &[Ring]) -> Mesh {
    let mut m = Mesh {
        closed: true,
        ..Mesh::default()
    };
    let last = (rings.len() - 1).max(1) as f32;
    for (i, r) in rings.iter().enumerate() {
        let flat = (1.0 - r.lean * r.lean).max(0.0).sqrt();
        for j in 0..=AROUND {
            let (s, c) = ((j % AROUND) as f32 / AROUND as f32 * TAU).sin_cos();
            let out = add(by(r.side, c), by(r.over, s));
            m.points.push(add(r.at, by(out, r.r)));
            m.normals.push(add(by(out, flat), by(r.way, r.lean)));
            m.uv.push([i as f32 / last, j as f32 / AROUND as f32]);
        }
    }
    let n = AROUND as u32 + 1;
    for i in 0..rings.len() - 1 {
        for j in 0..AROUND as u32 {
            let a = i as u32 * n + j;
            let (b, c, d) = (a + 1, a + n + 1, a + n);
            if rings[i].r > 0.0 {
                m.faces.push([a, b, c]);
            }
            if rings[i + 1].r > 0.0 {
                m.faces.push([a, c, d]);
            }
        }
    }
    m
}
