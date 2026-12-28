use crate::sound::dsp::curve::{along, Env, STEP};
use crate::sound::dsp::filter::{through, Filter, Shape};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::{cents, hz, sine, Osc};
use crate::sound::music::voice::Note;
use crate::sound::SR;

// Several saws a little beside each other on each side, behind a filter that opens slowly and breathes.
struct Bed {
    env: Env,
    // Cents that the saws of one side lie apart.
    apart: &'static [f32],
    // The filter in hertz, closed and open, and how much of it follows the note.
    dark: f32,
    light: f32,
    q: f32,
    // A slow shake of the pitch: times a second, and cents.
    shake: (f32, f32),
    deep: f32,
}

const PAD: Bed = Bed {
    env: Env {
        rise: 0.42,
        fall: 2.0,
        hold: 0.82,
        leave: 0.5,
    },
    apart: &[-6.5, 0.5, 7.0],
    dark: 380.0,
    light: 2_600.0,
    q: 0.75,
    shake: (0.31, 2.5),
    deep: 0.3,
};
const STRINGS: Bed = Bed {
    env: Env {
        rise: 0.3,
        fall: 1.5,
        hold: 0.86,
        leave: 0.28,
    },
    apart: &[-9.0, 1.0, 8.0],
    dark: 900.0,
    light: 4_600.0,
    q: 0.7,
    shake: (5.1, 5.0),
    deep: 0.0,
};

impl Bed {
    fn play(&self, n: &Note) -> Stereo {
        let mut c = n.chance("bed");
        let f = hz(n.note);
        let mut out = Stereo::secs(n.secs + self.env.tail().min(2.6));
        let len = out.len();
        let top = self.dark * (self.light / self.dark).powf(n.open) + f * 1.2;
        for side in [&mut out.l, &mut out.r] {
            let mut saws: Vec<(Osc, f32, f32)> = self
                .apart
                .iter()
                .map(|a| {
                    let own = f * cents(a + c.within(-1.5, 1.5));
                    (Osc::new(own, c.unit()), own, c.unit())
                })
                .collect();
            let mut deep = Osc::new(f * 0.5, c.unit());
            let mut low = [Filter::low(top), Filter::low(top)];
            let breath = (c.unit(), c.within(0.11, 0.19));
            let each = 0.32 / (self.apart.len() as f32).sqrt();
            along(
                len,
                |t| self.env.at(t, n.secs),
                |i, g| {
                    if i % (STEP * 4) == 0 {
                        let t = i as f32 / SR;
                        let hz =
                            top * (1.0 + 0.22 * sine(t * breath.1 + breath.0)) * (0.6 + 0.4 * g);
                        low.iter_mut()
                            .for_each(|l| l.turn(Shape::Low { hz, q: self.q }));
                        let grown = (t / 0.6).min(1.0);
                        for (o, own, from) in &mut saws {
                            let shake = sine(t * self.shake.0 * (1.0 + *from * 0.12) + *from);
                            o.tune(*own * (1.0 + shake * self.shake.1 * grown * 0.000_578));
                        }
                    }
                    let v: f32 = saws.iter_mut().map(|s| s.0.saw()).sum::<f32>() * each;
                    let v = through(&mut low, v) + self.deep * 0.4 * deep.sine();
                    side[i] = v * g * (0.45 + 0.55 * n.loud);
                },
            );
        }
        out
    }
}

pub fn pad(n: &Note) -> Stereo {
    PAD.play(n)
}

pub fn strings(n: &Note) -> Stereo {
    STRINGS.play(n)
}

// Pure tones that come and go each in its own time, with breath around them.
pub fn air(n: &Note) -> Stereo {
    let mut c = n.chance("air");
    let env = Env {
        rise: 0.9,
        fall: 3.0,
        hold: 0.85,
        leave: 0.6,
    };
    let f = hz(n.note);
    let mut out = Stereo::secs(n.secs + 2.8);
    let len = out.len();
    let parts = [
        (1.0, 0.5),
        (2.0, 0.2 + 0.1 * n.open),
        (3.0, 0.1 * n.open),
        (4.0, 0.06 * n.open),
    ];
    for side in [&mut out.l, &mut out.r] {
        for (times, loud) in parts {
            let mut o = Osc::new(f * times * cents(c.within(-3.0, 3.0)), c.unit());
            let (from, pace) = (c.unit(), c.within(0.09, 0.23));
            along(
                len,
                |t| env.at(t, n.secs) * loud * (0.7 + 0.3 * sine(t * pace + from)),
                |i, g| side[i] += o.sine() * g,
            );
        }
        let mut breath = Filter::band(f * 4.0, 5.0);
        along(
            len,
            |t| env.at(t, n.secs) * 0.22 * (0.4 + n.open),
            |i, g| side[i] += breath.run(c.both()) * g,
        );
    }
    out.gain(0.45 + 0.55 * n.loud);
    out
}
