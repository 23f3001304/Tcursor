pub mod speech;

use super::time::place::Placed;
use crate::sound::dsp::curve::smooth;
use crate::sound::dsp::filter::{gain, Filter, Shape};
use crate::sound::dsp::level::limit::limit;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::music::LOUD;
use crate::sound::SR;
use speech::{Speech, PER_SEC};

// Music under speech: this much softer than the voice, but never louder than `UNDER` and never lost, in LUFS.
const BESIDE: f32 = 7.0;
const UNDER: f32 = -20.0;
const FAINTEST: f32 = -31.0;
// An effect goes down by this part of what the music does.
const EFFECTS_PART: f32 = 0.35;
// Where the words are understood, the music makes a little more room.
const CLEAR: Shape = Shape::Bell {
    hz: 2_300.0,
    q: 0.6,
    db: -4.0,
};
const MOST_DB: f32 = -1.0;

// The way the film's own sounds go down while somebody speaks.
pub struct Ducking {
    curve: Vec<f32>,
    deep_db: f32,
}

impl Ducking {
    pub fn of(speech: &Speech, secs: f64) -> Self {
        let under = (speech.loud - BESIDE).clamp(FAINTEST, UNDER);
        Self {
            curve: speech.curve(secs),
            deep_db: LOUD - under,
        }
    }

    // From 0 to 1 at a sample of the film.
    fn at(&self, i: usize) -> f32 {
        let x = i as f32 * PER_SEC as f32 / SR;
        let k = (x as usize).min(self.curve.len() - 2);
        let part = (x - k as f32).min(1.0);
        self.curve[k] + (self.curve[k + 1] - self.curve[k]) * part
    }
}

struct Fades {
    first: f32,
    last: f32,
    len: usize,
}

impl Fades {
    fn at(&self, i: usize) -> f32 {
        let a = if self.first > 0.0 {
            smooth(i as f32 / self.first)
        } else {
            1.0
        };
        let left = (self.len - i) as f32;
        let b = if self.last > 0.0 {
            smooth(left / self.last)
        } else {
            1.0
        };
        a * b
    }
}

// Lays one sound over the film.
pub fn lay(over: &mut Stereo, p: &Placed, x: &Stereo, duck: &Ducking) {
    let from = (p.at * SR as f64).round() as i64;
    let fades = Fades {
        first: p.item.fade_in_ms as f32 / 1000.0 * SR,
        last: p.item.fade_out_ms as f32 / 1000.0 * SR,
        len: x.len(),
    };
    let music = p.item.is_music();
    let deep = duck.deep_db
        * match music {
            true => 1.0,
            false if p.item.is_speech() => 0.0,
            false => EFFECTS_PART,
        };
    let mut clear = [Filter::new(CLEAR), Filter::new(CLEAR)];
    let first = (-from).max(0) as usize;
    let last = (over.len() as i64 - from).clamp(0, x.len() as i64) as usize;
    for i in first..last {
        let at = (from + i as i64) as usize;
        let down = duck.at(at);
        let (mut l, mut r) = (x.l[i], x.r[i]);
        if music {
            let (a, b) = (clear[0].run(l), clear[1].run(r));
            (l, r) = (l + (a - l) * down, r + (b - r) * down);
        }
        let mut g = p.item.gain * fades.at(i);
        if down > 0.0 {
            g *= gain(-deep * down);
        }
        over.l[at] += l * g;
        over.r[at] += r * g;
    }
}

pub fn finish(x: &mut Stereo) {
    limit(x, gain(MOST_DB));
}

#[cfg(test)]
#[path = "mix_tests.rs"]
mod tests;
