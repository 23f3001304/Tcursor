mod ears;
mod inset;
mod line;

use super::super::scene::Mesh;
use super::kept::{kept, sound};
use inset::{inset, Rim};
use line::{bodies, untangled, Body, P2};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

// Rows of faces over a round edge.
const STEPS: usize = 5;

// Closed outlines pulled to a body `deep` thick around z 0, with edges as round as asked for:
// letters and logos. The outlines are straight pieces in walking order with y down, holes run the
// other way round; the body has y up. Its picture coordinates go over the room that the outlines
// take.
pub fn pull(edges: &[[P2; 2]], deep: f32, round: f32) -> Arc<Mesh> {
    let deep = sound(deep);
    let round = sound(round).min(deep / 2.0);
    let mut key: Vec<f32> = edges.iter().flatten().flatten().copied().collect();
    key.extend([deep, round]);
    kept(9, &key, || {
        let all = bodies(edges, round);
        let mut m = Mesh {
            closed: true,
            ..Mesh::default()
        };
        for b in &all {
            body(&mut m, b, deep / 2.0, round);
        }
        let [lo, hi] = m.room();
        let size = [0, 1].map(|i| (hi[i] - lo[i]).max(1e-9));
        m.uv = m
            .points
            .iter()
            .map(|p| [(p[0] - lo[0]) / size[0], (hi[1] - p[1]) / size[1]])
            .collect();
        m
    })
}

// A flat slab with round corners, `corner` seen from the front and `round` along its edges.
pub fn card(wide: f32, high: f32, deep: f32, corner: f32, round: f32) -> Arc<Mesh> {
    let (w, h) = (sound(wide) / 2.0, sound(high) / 2.0);
    let r = sound(corner).min(w).min(h);
    let steps = if r > 1e-6 { 16 } else { 0 };
    let mut line: Vec<P2> = vec![];
    for (i, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .iter()
        .enumerate()
    {
        for k in 0..=steps {
            let turn = (i as f32 + k as f32 / steps.max(1) as f32) * FRAC_PI_2;
            let (s, c) = turn.sin_cos();
            line.push([sx * (w - r) + c * r, sy * (h - r) + s * r]);
        }
    }
    let n = line.len();
    let edges: Vec<[P2; 2]> = (0..n).map(|i| [line[i], line[(i + 1) % n]]).collect();
    pull(&edges, deep, round)
}

fn body(m: &mut Mesh, b: &Body, half: f32, round: f32) {
    let rims: Vec<Rim> = inset(b, round);
    for r in &rims {
        wall(m, r, half);
    }
    let flat = rims.into_iter().map(|r| r.inner).collect();
    for b in untangled(flat) {
        let (points, faces) = ears::filled(&b.loops);
        for way in [1.0, -1.0] {
            let from = m.points.len() as u32;
            for p in &points {
                m.points.push([p[0], p[1], half * way]);
                m.normals.push([0.0, 0.0, way]);
            }
            m.faces.extend(faces.iter().map(|f| match way > 0.0 {
                true => f.map(|i| i + from),
                false => [f[0], f[2], f[1]].map(|i| i + from),
            }));
        }
    }
}

// The side of a body along one of its outlines, from the front over the round edge to the back.
fn wall(m: &mut Mesh, r: &Rim, half: f32) {
    let n = r.outer.len();
    let edge = r.depth.iter().any(|d| *d > 1e-7);
    let steps = if edge { STEPS } else { 0 };
    let row = |front: bool, k: usize| (front, k as f32 / steps.max(1) as f32 * FRAC_PI_2);
    let mut rows: Vec<(bool, f32)> = (0..=steps).rev().map(|k| row(true, k)).collect();
    rows.extend((0..=steps).map(|k| row(false, k)));
    for i in 0..n {
        let j = (i + 1) % n;
        // Each piece has its own corners. Their normals are shared where the outline runs on
        // smoothly.
        let from = m.points.len() as u32;
        for (at, normal) in [(i, r.ways[i][1]), (j, r.ways[j][0])] {
            let (p, q, d) = (r.outer[at], r.inner[at], r.depth[at]);
            for (front, turn) in &rows {
                let (s, c) = turn.sin_cos();
                let way = if *front { 1.0 } else { -1.0 };
                // At the end of the round edge the wall meets the flat side in the same numbers.
                let (k, z) = match steps > 0 && *turn >= FRAC_PI_2 {
                    true => (1.0, half),
                    false => (1.0 - c, half - d * (1.0 - s)),
                };
                m.points
                    .push([p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, z * way]);
                m.normals.push([normal[0] * c, normal[1] * c, s * way]);
            }
        }
        let l = rows.len() as u32;
        for k in 0..l - 1 {
            let (a, b, c, d) = (from + k, from + k + 1, from + l + k + 1, from + l + k);
            m.faces.extend([[a, b, c], [a, c, d]]);
        }
    }
}

#[cfg(test)]
#[path = "pull_tests.rs"]
mod tests;
