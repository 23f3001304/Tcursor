use super::super::place::{add, by, unit, P3};
use super::super::scene::Mesh;
use super::kept::{kept, sound};
use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

const STEPS: usize = 6;

// A box around the middle with edges as round as asked for, at most half of its shortest side.
pub fn cube(size: P3, round: f32) -> Arc<Mesh> {
    let half = size.map(|v| sound(v) / 2.0);
    let round = sound(round).min(half[0]).min(half[1]).min(half[2]);
    kept(1, &[half[0], half[1], half[2], round], || made(half, round))
}

fn made(half: P3, round: f32) -> Mesh {
    let mut m = Mesh {
        closed: true,
        ..Mesh::default()
    };
    let steps = if round > 1e-6 { STEPS } else { 0 };
    // Across a side: the round edge, the flat part, the other round edge.
    let turns: Vec<(f32, f32)> = (0..=steps)
        .rev()
        .map(|i| (-1.0, i as f32 / steps.max(1) as f32))
        .chain((0..=steps).map(|i| (1.0, i as f32 / steps.max(1) as f32)))
        .collect();
    let n = turns.len();
    for side in 0..6 {
        let (axis, way) = (side / 2, if side % 2 == 0 { 1.0f32 } else { -1.0 });
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let from = m.points.len() as u32;
        for (sv, tv) in &turns {
            for (su, tu) in &turns {
                let mut inner = [0.0f32; 3];
                let mut out = [0.0f32; 3];
                inner[axis] = way * (half[axis] - round);
                inner[u] = su * (half[u] - round);
                inner[v] = sv * (half[v] - round);
                out[axis] = way;
                out[u] = su * (tu * FRAC_PI_4).tan();
                out[v] = sv * (tv * FRAC_PI_4).tan();
                let normal = unit(out);
                let p = add(inner, by(normal, round));
                m.points.push(p);
                m.normals.push(normal);
                m.uv.push(over(axis, way, p, half));
            }
        }
        for y in 0..n as u32 - 1 {
            for x in 0..n as u32 - 1 {
                let a = from + y * n as u32 + x;
                let (b, c, d) = (a + 1, a + n as u32 + 1, a + n as u32);
                if way > 0.0 {
                    m.faces.extend([[a, b, c], [a, c, d]]);
                } else {
                    m.faces.extend([[a, c, b], [a, d, c]]);
                }
            }
        }
    }
    m
}

// Each side shows the whole picture, upright when it is seen from there.
fn over(axis: usize, way: f32, p: P3, half: P3) -> [f32; 2] {
    let (across, up) = match axis {
        0 => (-way * p[2] / half[2].max(1e-9), p[1] / half[1].max(1e-9)),
        1 => (p[0] / half[0].max(1e-9), -way * p[2] / half[2].max(1e-9)),
        _ => (way * p[0] / half[0].max(1e-9), p[1] / half[1].max(1e-9)),
    };
    [0.5 + across / 2.0, 0.5 - up / 2.0]
}
