use crate::sound::dsp::chance::Pink;
use crate::sound::dsp::curve::along;
use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::Osc;
use crate::sound::effects::kit::{Make, Wander};

// Soft noise that is different on both sides, under `hz`.
fn hush(m: &Make, name: &str, hz: f32) -> Stereo {
    let mut c = m.chance(name);
    let mut out = Stereo::silent(m.len());
    for side in [&mut out.l, &mut out.r] {
        let (mut pink, mut f, mut deep) = (Pink::default(), Filter::low(hz), Filter::high(38.0));
        for v in side.iter_mut() {
            *v = deep.run(f.run(pink.next(c.both())));
        }
    }
    out
}

pub fn room_tone(m: &Make) -> Stereo {
    let mut out = hush(m, "room", m.by(420.0, 1_300.0) * m.up());
    let mut c = m.chance("room-sway");
    let sway = Wander::new(&mut c, m.secs, 0.35);
    out.tint(&[Shape::Bell {
        hz: 180.0 * m.up(),
        q: 1.1,
        db: 3.0,
    }]);
    let n = out.len();
    let mut g = vec![0.0; n];
    along(n, |t| 1.0 + 0.1 * sway.at(t), |i, v| g[i] = v);
    for i in 0..n {
        out.l[i] *= g[i];
        out.r[i] *= g[i];
    }
    out
}

// A machine that runs: the mains with its overtones, slightly beside each other, and a fan.
pub fn hum(m: &Make) -> Stereo {
    let mut c = m.chance("hum");
    let mut out = hush(m, "fan", 640.0 * m.up());
    out.gain(0.55);
    let root = 55.0 * m.up();
    let fan = Wander::new(&mut c, m.secs, 0.6);
    let parts = [
        (1.0, 0.5),
        (2.0, 0.42),
        (3.0, 0.16),
        (4.0, 0.2),
        (6.0, 0.08),
        (8.0, 0.045),
        (11.0, 0.02),
    ];
    for (times, loud) in parts {
        for side in [&mut out.l, &mut out.r] {
            let off = c.within(-0.35, 0.35);
            let mut a = Osc::new(root * times, c.unit());
            let mut b = Osc::new(root * times + off, c.unit());
            along(
                m.len(),
                |t| loud * m.by(0.28, 0.5) * (1.0 + 0.12 * fan.at(t)),
                |i, g| side[i] += (a.sine() + 0.55 * b.sine()) * g,
            );
        }
    }
    out
}
