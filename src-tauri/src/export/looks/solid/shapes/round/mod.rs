pub mod along;
mod spin;

use super::super::scene::Mesh;
use super::kept::{kept, sound};
use spin::{curved, rounded, spin, Knot};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const AROUND: usize = 64;

pub fn ball(radius: f32) -> Arc<Mesh> {
    let r = sound(radius);
    kept(2, &[r], || {
        spin(
            &bow([0.0, 0.0], r, -FRAC_PI_2, FRAC_PI_2, 32),
            AROUND,
            false,
        )
    })
}

// A part of a circle as a line, from one angle to the other.
fn bow(at: [f32; 2], r: f32, from: f32, to: f32, steps: usize) -> Vec<Knot> {
    (0..=steps)
        .map(|i| {
            let (s, c) = (from + (to - from) * i as f32 / steps as f32).sin_cos();
            // The ends of a ball lie on the axis exactly.
            let c = if at[0] == 0.0 && c.abs() < 1e-6 {
                0.0
            } else {
                c
            };
            Knot {
                at: [at[0] + r * c, at[1] + r * s],
                way: [c, s],
            }
        })
        .collect()
}

// A pill, `long` from end to end.
pub fn capsule(long: f32, radius: f32) -> Arc<Mesh> {
    let r = sound(radius).min(sound(long) / 2.0);
    let half = sound(long) / 2.0 - r;
    kept(3, &[half, r], || {
        let mut line = bow([0.0, -half], r, -FRAC_PI_2, 0.0, 16);
        line.extend(bow([0.0, half], r, 0.0, FRAC_PI_2, 16));
        spin(&line, AROUND, false)
    })
}

// A tube `long` high. `inner` is the radius of its hole, 0 for a solid one, and `round` softens its
// edges.
pub fn tube(long: f32, radius: f32, inner: f32, round: f32) -> Arc<Mesh> {
    let (h, r) = (sound(long) / 2.0, sound(radius));
    let (inner, round) = (sound(inner).min(r * 0.995), sound(round));
    kept(4, &[h, r, inner, round], || match inner > 1e-6 {
        true => {
            let line = [[inner, -h], [r, -h], [r, h], [inner, h]];
            spin(&rounded(&line, round, true), AROUND, true)
        }
        false => {
            let line = [[0.0, -h], [r, -h], [r, h], [0.0, h]];
            spin(&rounded(&line, round, false), AROUND, false)
        }
    })
}

// A cone that ends in a flat top of radius `top`, 0 for a point.
pub fn cone(long: f32, low: f32, top: f32, round: f32) -> Arc<Mesh> {
    let (h, low, top, round) = (sound(long) / 2.0, sound(low), sound(top), sound(round));
    kept(5, &[h, low, top, round], || {
        let mut line = vec![[0.0, -h], [low, -h], [top, h]];
        if top > 1e-6 {
            line.push([0.0, h]);
        } else {
            // The tip is as round as the edge.
            line.push([-low, -h]);
        }
        let mut line = rounded(&line, round, false);
        line.retain(|k| k.at[0] > -1e-6);
        if let Some(last) = line.last_mut() {
            last.at[0] = 0.0;
        }
        spin(&line, AROUND, false)
    })
}

// A ring that lies flat. `radius` goes to the middle of its body, which is `thick` in radius.
pub fn ring(radius: f32, thick: f32) -> Arc<Mesh> {
    let (r, thick) = (sound(radius), sound(thick).min(sound(radius)));
    kept(6, &[r, thick], || {
        let mut line = bow([r.max(1e-6), 0.0], thick, -PI, PI, 32);
        let first = line[0].at;
        line.last_mut().into_iter().for_each(|l| l.at = first);
        spin(&line, AROUND + 32, true)
    })
}

// A line of [distance from the axis, height] from the bottom to the top, turned around the upright
// axis. `smooth` runs a curve through the points, otherwise every point is an edge.
pub fn turned(line: &[[f32; 2]], smooth: bool) -> Arc<Mesh> {
    let ok = |p: &&[f32; 2]| p.iter().all(|v| v.is_finite());
    let line: Vec<[f32; 2]> = line
        .iter()
        .filter(ok)
        .take(512)
        .map(|p| [sound(p[0]), p[1].clamp(-1e4, 1e4)])
        .collect();
    let mut key: Vec<f32> = line.iter().flatten().copied().collect();
    key.push(smooth as u8 as f32);
    kept(7, &key, || match smooth {
        true => spin(&curved(&line), AROUND + 32, false),
        false => spin(&rounded(&line, 0.0, false), AROUND + 32, false),
    })
}
