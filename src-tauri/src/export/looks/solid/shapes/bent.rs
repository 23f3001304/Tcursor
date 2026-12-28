use super::super::place::{by, P3};
use super::super::scene::Mesh;
use super::kept::{kept, sound};
use std::sync::Arc;

// Into how many upright pieces a card is cut for each round corner and for the bend.
const CORNER: usize = 10;
const BEND: usize = 48;

// A card as thick as it is deep, bent around its upright axis by `curl` degrees with its picture on the inner
// side. Below zero the picture is outside.
pub fn bent(size: P3, corner: f32, curl: f32) -> Arc<Mesh> {
    let [w, h, deep] = size.map(sound);
    let corner = sound(corner).min(w / 2.0).min(h / 2.0);
    let curl = if curl.is_finite() {
        curl.clamp(-340.0, 340.0)
    } else {
        0.0
    };
    kept(12, &[w, h, deep, corner, curl], || {
        made([w, h, deep], corner, curl.to_radians())
    })
}

fn made([w, h, deep]: P3, corner: f32, curl: f32) -> Mesh {
    let mut m = Mesh {
        closed: true,
        ..Mesh::default()
    };
    // Where the upright lines are, and how high the card is there.
    let (mut lines, half) = (vec![], w / 2.0);
    if corner > 0.0 {
        let round = (0..CORNER).map(|i| {
            let (s, c) = (i as f32 / CORNER as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
            [half - corner + corner * c, h / 2.0 - corner + corner * s]
        });
        lines.extend(round);
    }
    let flat = half - corner;
    lines.extend((0..=BEND / 2).map(|i| [flat * (1.0 - i as f32 / (BEND / 2) as f32), h / 2.0]));
    let left = lines[..lines.len() - 1].iter().map(|[x, y]| [-x, *y]);
    let mut all: Vec<[f32; 2]> = left.collect();
    all.extend(lines.iter().rev());

    let far = w / curl;
    // A point of the card and the way its picture looks there.
    let on = |x: f32, y: f32, z: f32| {
        let (s, c) = (x / far).sin_cos();
        let way = [-s, 0.0, c];
        let mid = [far * s, y, far * (1.0 - c)];
        (std::array::from_fn(|i| mid[i] + way[i] * z), way)
    };
    for (z, k) in [(deep / 2.0, 1.0f32), (-deep / 2.0, -1.0)] {
        let from = m.points.len() as u32;
        for [x, y] in &all {
            for y in [*y, -y] {
                let (p, way) = on(*x, y, z);
                m.points.push(p);
                m.normals.push(by(way, k));
                m.uv.push([0.5 + x / w * k, 0.5 - y / h]);
            }
        }
        for i in 0..all.len() as u32 - 1 {
            let [a, b, c, d] = [0, 1, 2, 3].map(|n| from + i * 2 + n);
            match k > 0.0 {
                true => m.faces.extend([[a, b, d], [a, d, c]]),
                false => m.faces.extend([[a, d, b], [a, c, d]]),
            }
        }
    }
    // The rim, along the top to the right and back along the bottom.
    let n = all.len();
    let around: Vec<[f32; 2]> = all
        .iter()
        .copied()
        .chain(all.iter().rev().map(|[x, y]| [*x, -y]))
        .collect();
    for i in 0..n * 2 {
        let (a, b) = (around[i], around[(i + 1) % (n * 2)]);
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        if long < 1e-9 {
            continue;
        }
        let out = [(a[1] - b[1]) / long, (b[0] - a[0]) / long];
        let from = m.points.len() as u32;
        for [x, y] in [a, b] {
            for z in [deep / 2.0, -deep / 2.0] {
                let (p, way) = on(x, y, z);
                m.points.push(p);
                // To the right on the card is square to the way it looks.
                m.normals.push([out[0] * way[2], out[1], -out[0] * way[0]]);
                m.uv.push([0.5 + x / w, 0.5 - y / h]);
            }
        }
        m.faces
            .extend([[from, from + 2, from + 3], [from, from + 3, from + 1]]);
    }
    m
}
