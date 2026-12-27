use super::at::*;
use crate::edit::words::motion::{Shape, Wave, What};
use crate::export::looks::ink::kit::rnd;
use std::f32::consts::TAU;

// Chance that glides from one value to the next.
fn drift(phase: f32, k: f32) -> f32 {
    let (i, f) = (phase.floor(), phase - phase.floor());
    let at = |i: f32| rnd((i.rem_euclid(4096.0)) as usize + 1, k) * 2.0 - 1.0;
    let s = f * f * (3.0 - 2.0 * f);
    at(i) + (at(i + 1.0) - at(i)) * s
}

fn swing(shape: Shape, phase: f32, k: f32) -> f32 {
    let part = phase.rem_euclid(1.0);
    match shape {
        Shape::Sway => (phase * TAU).sin(),
        // Two knocks close to each other, then a rest, as a heart does.
        Shape::Beat => {
            let knock = |at: f32| {
                let d = (part - at) / 0.055;
                (-d * d).exp()
            };
            knock(0.12) + 0.6 * knock(0.32)
        }
        Shape::Hop => {
            let p = (part / 0.6).min(1.0);
            4.0 * p * (1.0 - p)
        }
        Shape::Shake => rnd((phase.floor().rem_euclid(4096.0)) as usize + 1, k) * 2.0 - 1.0,
        Shape::Drift => drift(phase, k),
        Shape::Round => phase,
    }
}

// Moves a group that is number `i` of its kind.
pub fn sway(at: &mut At, w: &Wave, i: usize, run: f32) {
    let own = match w.shape {
        Shape::Shake | Shape::Drift => i as f32 * 3.7 + w.what as usize as f32 * 0.61,
        _ => 0.0,
    };
    let v = swing(w.shape, run / w.secs - w.lag * i as f32, 5.0 + own) * w.much;
    let a = &mut at.0;
    // A hop goes up.
    let up = if w.shape == Shape::Hop { -v } else { v };
    match w.what {
        What::X => a[X] += v,
        What::Y => a[Y] += up,
        What::Z => a[Z] += v,
        What::Turn => a[TURN] += v,
        What::Flip => a[FLIP] += v,
        What::Spin => a[SPIN] += v,
        What::Slant => a[SLANT] += v,
        What::Size => a[SIZE] *= (1.0 + v).max(0.0),
        What::Wide => a[WIDE] *= (1.0 + v).max(0.0),
        What::Tall => a[TALL] *= (1.0 + v).max(0.0),
        What::Alpha => a[ALPHA] *= (1.0 - w.much.abs() * 0.5 + v * 0.5).clamp(0.0, 1.0),
        What::Blur => a[BLUR] += v.max(0.0),
        What::Bold => a[BOLD] += v,
        What::Apart => a[APART] += v,
        What::Weight => a[WEIGHT] += v,
        What::Width => a[WIDTH] += v,
        What::Room => a[ROOM] *= (1.0 + v).max(0.0),
    }
}
