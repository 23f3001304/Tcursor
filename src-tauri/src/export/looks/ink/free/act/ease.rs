use crate::edit::words::motion::Ease;
use crate::export::looks::core::space::{clamp01, over, soft};
use std::f32::consts::TAU;

fn bounce(p: f32) -> f32 {
    let (n, d) = (7.5625, 2.75);
    let at = |p: f32, up: f32| n * p * p + up;
    match p {
        p if p < 1.0 / d => at(p, 0.0),
        p if p < 2.0 / d => at(p - 1.5 / d, 0.75),
        p if p < 2.5 / d => at(p - 2.25 / d, 0.9375),
        p => at(p - 2.625 / d, 0.984375),
    }
}

// How far a movement is when this part of its time has gone by. Some go past 1 and come back.
pub fn ease(e: Ease, p: f32) -> f32 {
    let p = clamp01(p);
    if p <= 0.0 || p >= 1.0 {
        return p;
    }
    match e {
        Ease::Smooth => soft(p),
        Ease::Even => p,
        Ease::In => p * p * p,
        Ease::Out => 1.0 - (1.0 - p).powi(4),
        Ease::Snap => (1.0 - (-10.0 * p).exp2()) / (1.0 - (-10.0f32).exp2()),
        Ease::Over => over(p, 2.1),
        // Three swings that die away; the last bit of them is taken out so that it ends at rest.
        Ease::Spring => {
            let fade = (-6.5 * p).exp() * (1.0 - p * p * p);
            1.0 - fade * (p * TAU * 2.1).cos()
        }
        Ease::Bounce => bounce(p),
        Ease::Ticks => (p * 6.0).floor() / 5.0,
    }
    .min(1.6)
}
