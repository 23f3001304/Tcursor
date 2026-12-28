use crate::sound::dsp::curve::{along, Env};
use crate::sound::dsp::filter::{through, Filter, Shape};
use crate::sound::dsp::level::press::soft;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::{cents, hz, Osc};
use crate::sound::music::voice::Note;
use crate::sound::SR;

// A bass is the same on both sides: what is deep has no place.
struct Low {
    env: Env,
    // How loud the pure tone and the saws are.
    pure: f32,
    saws: f32,
    apart: f32,
    // The filter of the saws at rest and at the touch, and how fast it shuts.
    rest: f32,
    up: f32,
    shuts: f32,
    drive: f32,
}

impl Low {
    fn play(&self, n: &Note) -> Stereo {
        let f = hz(n.note);
        let mut x = vec![0.0; ((n.secs + self.env.tail()) * SR) as usize];
        let mut pure = Osc::new(f, 0.0);
        let mut a = Osc::new(f * cents(self.apart), 0.0);
        let mut b = Osc::new(f * cents(-self.apart), 0.37);
        let mut low = [Filter::low(self.rest), Filter::low(self.rest)];
        let open = (0.35 + 0.65 * n.open) * (0.5 + 0.5 * n.loud);
        let back = 1.0 / self.drive.powf(0.6);
        along(
            x.len(),
            |t| self.env.at(t, n.secs),
            |i, g| {
                if i % 32 == 0 {
                    let t = i as f32 / SR;
                    let hz = self.rest + (self.up - self.rest) * open * (-t / self.shuts).exp() + f;
                    low[0].turn(Shape::Low { hz, q: 0.85 });
                    low[1].turn(Shape::Low {
                        hz: hz * 1.2,
                        q: 0.6,
                    });
                }
                let rich = through(&mut low, (a.saw() + b.saw()) * 0.5);
                let v = pure.sine() * self.pure + rich * self.saws;
                x[i] = soft(v * g * self.drive) * back * (0.55 + 0.45 * n.loud);
            },
        );
        Stereo::from_mono(&x, 0.0)
    }
}

// Nearly a pure tone, with just enough above it to be heard on a small speaker.
pub fn sub(n: &Note) -> Stereo {
    Low {
        env: Env {
            rise: 0.008,
            fall: 0.9,
            hold: 0.7,
            leave: 0.035,
        },
        pure: 0.8,
        saws: 0.22,
        apart: 0.0,
        rest: 160.0,
        up: 520.0,
        shuts: 0.09,
        drive: 1.5,
    }
    .play(n)
}

pub fn round(n: &Note) -> Stereo {
    Low {
        env: Env {
            rise: 0.004,
            fall: 0.45,
            hold: 0.45,
            leave: 0.04,
        },
        pure: 0.6,
        saws: 0.55,
        apart: 3.0,
        rest: 190.0,
        up: 1_050.0,
        shuts: 0.12,
        drive: 1.6,
    }
    .play(n)
}

// Held and dark, for the ground under a wide picture.
pub fn deep(n: &Note) -> Stereo {
    Low {
        env: Env {
            rise: 0.12,
            fall: 2.0,
            hold: 0.85,
            leave: 0.3,
        },
        pure: 0.6,
        saws: 0.5,
        apart: 6.0,
        rest: 210.0,
        up: 380.0,
        shuts: 0.8,
        drive: 1.4,
    }
    .play(n)
}

// Short and rough, as low strings that all start with the bow.
pub fn pulse(n: &Note) -> Stereo {
    Low {
        env: Env {
            rise: 0.007,
            fall: 0.13,
            hold: 0.18,
            leave: 0.05,
        },
        pure: 0.35,
        saws: 0.8,
        apart: 8.0,
        rest: 260.0,
        up: 1_700.0,
        shuts: 0.07,
        drive: 1.9,
    }
    .play(n)
}
