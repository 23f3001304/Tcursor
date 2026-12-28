use super::Note;
use crate::sound::dsp::curve::{along, falls, smooth, Env};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::{hz, sine, Osc};
use crate::sound::dsp::tone::ring::ring;
use crate::sound::SR;

// A bar, a tongue or a glass that is struck: its tones above the lowest one, how loud each is, and how long
// it rings in seconds to a third at the middle C.
#[derive(Clone, Copy, Debug)]
pub struct Struck {
    parts: [(f32, f32, f32); 5],
    // How much shorter high notes ring: the notes that halve it.
    halves: f32,
    // How much of the upper tones is left when it is struck softly.
    soft: f32,
    knock: (f32, f32),
}

pub const MARIMBA: Struck = Struck {
    parts: [
        (1.0, 1.0, 0.3),
        (3.93, 0.3, 0.075),
        (9.24, 0.1, 0.028),
        (2.0, 0.05, 0.12),
        (0.5, 0.06, 0.12),
    ],
    halves: 15.0,
    soft: 0.3,
    knock: (820.0, 0.08),
};
pub const KALIMBA: Struck = Struck {
    parts: [
        (1.0, 1.0, 0.62),
        (2.0, 0.14, 0.34),
        (3.01, 0.07, 0.2),
        (5.93, 0.13, 0.06),
        (8.9, 0.05, 0.03),
    ],
    halves: 20.0,
    soft: 0.4,
    knock: (1_900.0, 0.09),
};
pub const GLASS: Struck = Struck {
    parts: [
        (1.0, 1.0, 1.05),
        (2.32, 0.2, 0.5),
        (4.25, 0.09, 0.24),
        (6.63, 0.04, 0.1),
        (0.5, 0.08, 0.6),
    ],
    halves: 26.0,
    soft: 0.4,
    knock: (3_800.0, 0.04),
};
pub const BELL: Struck = Struck {
    parts: [
        (1.0, 1.0, 0.8),
        (2.0, 0.34, 0.5),
        (3.0, 0.16, 0.28),
        (4.2, 0.1, 0.16),
        (5.4, 0.06, 0.09),
    ],
    halves: 22.0,
    soft: 0.35,
    knock: (4_600.0, 0.05),
};

impl Struck {
    pub fn play(&self, n: &Note) -> Stereo {
        let mut c = n.chance("struck");
        let f = hz(n.note);
        let long = 2f32.powf(-(n.note - 60.0) / self.halves);
        let secs = (self.parts[0].2 * long * 7.0).min(n.secs);
        let mut x = vec![0.0; (secs * SR) as usize];
        for (i, &(times, loud, ring_secs)) in self.parts.iter().enumerate() {
            let hard = if i == 0 {
                1.0
            } else {
                self.soft + (1.0 - self.soft) * n.loud
            };
            ring(
                &mut x,
                f * times * c.within(0.9994, 1.0006),
                loud * hard * 0.8,
                ring_secs * long,
            );
        }
        ring(&mut x, self.knock.0, self.knock.1 * (0.3 + n.loud), 0.006);
        for (i, v) in x.iter_mut().take(72).enumerate() {
            *v *= smooth(i as f32 / 72.0);
        }
        let mut out = Stereo::from_mono(&x, 0.0);
        out.gain(0.35 + 0.65 * n.loud);
        out
    }
}

// An electric piano: a tine beside a pickup. One tone bends another, less and less as it rings, and the pickup
// hears one half of the swing louder than the other. It moves slowly from side to side.
pub fn rhodes(n: &Note) -> Stereo {
    let mut c = n.chance("rhodes");
    let f = hz(n.note);
    let long = 2f32.powf(-(n.note - 60.0) / 24.0);
    let env = Env {
        rise: 0.002,
        fall: 1.1 * long,
        hold: 0.0,
        leave: 1.0,
    };
    let len = (n.secs.min(6.5 * long) * SR) as usize;
    let mut out = Stereo::silent(len);
    let mut own = Osc::new(f, 0.0);
    let mut other = Osc::new(f * c.within(0.9995, 1.0005), 0.0);
    let mut high = Osc::new(f * 13.96, 0.0);
    let bend = |t: f32| {
        (0.1 + 0.85 * n.loud * n.loud)
            * (0.35 * (-t / (0.7 * long)).exp() + 0.65 * (-t / 0.13).exp())
    };
    let (tine_keep, mut tine) = (falls(0.045), 0.05 + 0.13 * n.loud);
    let mut bends = vec![0.0; len];
    along(len, bend, |i, v| bends[i] = v);
    let sway = c.unit();
    let mut pan = vec![0.0; len];
    along(len, |t| 0.28 * sine(t * 4.3 + sway), |i, v| pan[i] = v);
    along(
        len,
        |t| env.at(t, n.secs) * (0.3 + 0.7 * n.loud),
        |i, g| {
            tine *= tine_keep;
            let v = own.pushed(bends[i] * 0.16 * other.sine()) + tine * high.sine();
            let v = (v + 0.16 * (v * v - 0.5)) * g * 0.75;
            let (a, b) = sides_near(pan[i]);
            out.l[i] = v * a;
            out.r[i] = v * b;
        },
    );
    out
}

// Close to the middle a straight line is as good as the real curve, and much cheaper.
fn sides_near(pan: f32) -> (f32, f32) {
    let k = pan * std::f32::consts::FRAC_PI_4;
    (1.0 - k, 1.0 + k)
}
