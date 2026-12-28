use crate::sound::dsp::curve::{along, Env};
use crate::sound::dsp::filter::{through, Filter, Shape};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::{cents, hz, Osc};
use crate::sound::music::voice::Note;
use crate::sound::SR;

// Saws whose filter shuts at once: the pluck and the short chord of electronic music.
struct Shut {
    env: Env,
    apart: &'static [f32],
    // The filter where it ends, how many times higher it begins, and how fast it shuts.
    rest: f32,
    up: f32,
    shuts: f32,
    q: f32,
}

const PLUCK: Shut = Shut {
    env: Env {
        rise: 0.002,
        fall: 0.24,
        hold: 0.0,
        leave: 0.08,
    },
    apart: &[-5.0, 5.0],
    rest: 230.0,
    up: 13.0,
    shuts: 0.075,
    q: 0.95,
};
const STAB: Shut = Shut {
    env: Env {
        rise: 0.004,
        fall: 0.3,
        hold: 0.12,
        leave: 0.07,
    },
    apart: &[-10.0, 0.0, 10.0],
    rest: 420.0,
    up: 6.0,
    shuts: 0.11,
    q: 0.9,
};

impl Shut {
    fn play(&self, n: &Note) -> Stereo {
        let mut c = n.chance("shut");
        let f = hz(n.note);
        let long = 2f32.powf(-(n.note - 60.0) / 30.0);
        let env = Env {
            fall: self.env.fall * long,
            ..self.env
        };
        let secs = (n.secs + env.tail()).min(env.fall * 7.0 + 0.1);
        let mut out = Stereo::secs(secs);
        let len = out.len();
        let up = self.up * (0.25 + 0.5 * n.open + 0.45 * n.loud);
        for (k, side) in [&mut out.l, &mut out.r].into_iter().enumerate() {
            let turn = if k == 0 { 1.0 } else { -1.0 };
            let mut saws: Vec<Osc> = self
                .apart
                .iter()
                .map(|a| Osc::new(f * cents(a * 0.6 + turn * 1.5), c.unit()))
                .collect();
            let mut deep = Osc::new(f, 0.0);
            let mut low = [Filter::low(1_000.0), Filter::low(1_000.0)];
            let each = 0.4 / (self.apart.len() as f32).sqrt();
            along(
                len,
                |t| env.at(t, n.secs),
                |i, g| {
                    if i % 32 == 0 {
                        let t = i as f32 / SR;
                        let hz = (self.rest + f) * (1.0 + up * (-t / self.shuts).exp());
                        low[0].turn(Shape::Low { hz, q: self.q });
                        low[1].turn(Shape::Low {
                            hz: hz * 1.3,
                            q: 0.6,
                        });
                    }
                    let v = saws.iter_mut().map(Osc::saw).sum::<f32>() * each + 0.2 * deep.sine();
                    side[i] = through(&mut low, v) * g * (0.35 + 0.65 * n.loud);
                },
            );
        }
        out
    }
}

pub fn pluck(n: &Note) -> Stereo {
    PLUCK.play(n)
}

pub fn stab(n: &Note) -> Stereo {
    STAB.play(n)
}
