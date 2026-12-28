use super::Note;
use crate::sound::dsp::curve::{falls, smooth};
use crate::sound::dsp::filter::{through, Filter};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::{cents, hz};
use crate::sound::dsp::tone::ring::ring;
use crate::sound::SR;

// A string that is struck or plucked, and what makes a piano, a guitar or a double bass of it.
#[derive(Clone, Copy, Debug)]
pub struct Strung {
    // Where it is touched, in parts of its length. Overtones that stand still there are missing.
    at: f32,
    // How fast the overtones get softer to the top, and the pitch above which they are gone, soft and loud.
    slope: f32,
    dull: f32,
    bright: f32,
    // Seconds to a third at the middle C, and how much sooner each overtone is gone.
    ring: f32,
    sink: f32,
    // How far the overtones are too high, as in thick strings.
    stiff: f32,
    // Cents between the two strings of a note.
    twin: f32,
    // The noise of the finger or the felt, and how high it is.
    touch: f32,
    touch_hz: f32,
    rise: f32,
    pub leave: f32,
}

pub const FELT: Strung = Strung {
    at: 0.115,
    slope: 1.05,
    dull: 700.0,
    bright: 2_300.0,
    ring: 1.25,
    sink: 0.2,
    stiff: 1.0,
    twin: 0.9,
    touch: 0.16,
    touch_hz: 520.0,
    rise: 0.004,
    leave: 0.16,
};
pub const PIANO: Strung = Strung {
    at: 0.12,
    slope: 0.9,
    dull: 1_500.0,
    bright: 5_200.0,
    ring: 1.5,
    sink: 0.16,
    stiff: 1.0,
    twin: 0.8,
    touch: 0.1,
    touch_hz: 1_100.0,
    rise: 0.002,
    leave: 0.14,
};
pub const NYLON: Strung = Strung {
    at: 0.19,
    slope: 1.0,
    dull: 1_300.0,
    bright: 4_200.0,
    ring: 0.62,
    sink: 0.42,
    stiff: 0.25,
    twin: 0.0,
    touch: 0.1,
    touch_hz: 2_400.0,
    rise: 0.0015,
    leave: 0.07,
};
pub const PIZZ: Strung = Strung {
    at: 0.21,
    slope: 0.95,
    dull: 1_100.0,
    bright: 3_600.0,
    ring: 0.13,
    sink: 0.3,
    stiff: 0.1,
    twin: 5.0,
    touch: 0.12,
    touch_hz: 1_500.0,
    rise: 0.002,
    leave: 0.08,
};
pub const UPRIGHT: Strung = Strung {
    at: 0.24,
    slope: 1.25,
    dull: 420.0,
    bright: 1_300.0,
    ring: 0.34,
    sink: 0.3,
    stiff: 0.3,
    twin: 0.0,
    touch: 0.2,
    touch_hz: 900.0,
    rise: 0.005,
    leave: 0.06,
};

const MOST: usize = 22;
const HIGHEST: f32 = 11_000.0;

impl Strung {
    pub fn play(&self, n: &Note) -> Stereo {
        let mut c = n.chance("strung");
        let len = n.secs;
        let f = hz(n.note);
        let cut = self.dull + (self.bright - self.dull) * n.loud;
        // Low strings are longer, thicker and ring for longer.
        let ring_secs = self.ring * 2f32.powf(-(n.note - 60.0) / 17.0);
        let stiff = self.stiff * 7.5e-5 * (0.072 * (n.note - 40.0)).exp();
        let mut out = Stereo::secs(len);
        let sides = [
            (&mut out.l, cents(-self.twin * 0.5)),
            (&mut out.r, cents(self.twin * 0.5)),
        ];
        let parts: Vec<(f32, f32, f32)> = (1..=MOST)
            .map(|k| {
                let k = k as f32;
                let at = (std::f32::consts::PI * k * self.at).sin().abs();
                let loud = at / k.powf(self.slope) * (-(k * f - f) / cut).exp();
                let high = k * f * (1.0 + stiff * k * k).sqrt();
                (
                    high,
                    loud * c.within(0.86, 1.14),
                    ring_secs / (1.0 + self.sink * (k - 1.0)),
                )
            })
            .filter(|p| p.0 < HIGHEST)
            .collect();
        let full = parts
            .iter()
            .map(|p| p.1 * p.1)
            .sum::<f32>()
            .sqrt()
            .max(1e-6);
        for (side, off) in sides {
            for &(high, loud, secs) in &parts {
                // Both strings push together at first and then against each other, so a note dies twice: fast
                // and then slowly.
                ring(side, high * off, loud / full * 0.7, secs * 0.55);
                ring(side, high * (2.0 - off), loud / full * 0.3, secs * 1.35);
            }
        }
        self.finish(n, &mut out, &mut c)
    }

    fn finish(
        &self,
        n: &Note,
        out: &mut Stereo,
        c: &mut crate::sound::dsp::chance::Chance,
    ) -> Stereo {
        let keep = falls(0.009);
        let mut loud = self.touch * (0.4 + 0.6 * n.loud);
        let mut f = [Filter::low(self.touch_hz), Filter::low(self.touch_hz)];
        for i in 0..out.len() {
            loud *= keep;
            let hand = if loud > 1e-5 {
                through(&mut f, c.both()) * loud
            } else {
                0.0
            };
            let g = smooth(i as f32 / (self.rise * SR));
            out.l[i] = (out.l[i] + hand) * g;
            out.r[i] = (out.r[i] + hand) * g;
        }
        // Harder is louder too, but less than it is brighter.
        out.gain(0.35 + 0.65 * n.loud);
        std::mem::take(out)
    }
}
