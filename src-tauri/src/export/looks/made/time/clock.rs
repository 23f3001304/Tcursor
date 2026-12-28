use crate::edit::made::{Made, On};
use crate::export::looks::core::clock::Clock;
use crate::export::looks::ink::free::act::ease::ease;

// How many pictures a second an effect counts that has no pace of its own.
const STEPS: f32 = 30.0;

// Where an effect is in its time: the seconds since it began and the number of the picture, both in steps when
// it has a pace of its own, how far it is through its block, and how far it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub t: f32,
    pub frame: f32,
    pub k: f32,
    pub p: f32,
}

// How far the effect is in, from 0 to 1. One for the whole video always is.
fn there(m: &Made, run: f32, len: f32, whole: bool) -> f32 {
    if whole {
        return 1.0;
    }
    let k = (len / (m.come + m.go).max(1e-3)).min(1.0);
    let side = |t: f32, secs: f32| match secs * k {
        s if s < 1e-3 => 1.0,
        s => ease(m.ease, t / s),
    };
    side(run, m.come).min(side(len - run, m.go))
}

impl Beat {
    pub fn of(m: &Made, run: f32, len: f32, whole: bool) -> Beat {
        // Drawn animation holds every picture for a while: its clock goes in steps.
        let (t, pace) = match m.fps {
            fps if fps > 0.0 => ((run * fps + 1e-3).floor() / fps, fps),
            _ => (run, STEPS),
        };
        let k = match m.on {
            On::Cut => Clock::new(run, len, 1.0, (0.0, 0.0)).through(),
            _ => (run / len.max(1e-3)).clamp(0.0, 1.0),
        };
        Beat {
            t,
            frame: (run * pace + 1e-3).floor(),
            k,
            p: there(m, t, len, whole),
        }
    }
}
