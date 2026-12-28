use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::curve::smooth;
use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::ring::ring;
use crate::sound::effects::kit::{blow, in_room, over, swell, Blow, Make, Wander};
use crate::sound::SR;

// The fibres that give way: many tiny cracks, as dense as `of` says, from 0 to 1.
fn cracks(out: &mut Stereo, c: &mut Chance, hz: f32, most: f32, of: impl Fn(f32) -> f32) {
    let n = out.len();
    for side in [&mut out.l, &mut out.r] {
        let mut f = Filter::new(Shape::Band { hz, q: 0.9 });
        let mut hit = 0.0f32;
        for (i, v) in side.iter_mut().enumerate() {
            let much = of(i as f32 / n as f32);
            if c.unit() < most * much / SR {
                hit = c.both() * c.unit() * (0.3 + much);
            }
            *v += f.run(hit) * 1.4;
            hit *= 0.55;
        }
    }
}

pub fn swish(m: &Make) -> Stereo {
    let mut c = m.chance("swish");
    let up = m.up() * c.within(0.93, 1.08);
    let shake = Wander::new(&mut c, m.secs, 42.0);
    let loud = |t: f32| swell(t, 0.42, 1.5, 1.9);
    let mut out = blow(m.len(), &mut c, 0.45, |t| Blow {
        hz: over(t, 0.42, [2_100.0, 4_600.0, 2_600.0]) * up,
        q: 0.7,
        loud: loud(t) * (0.8 + 0.35 * shake.at(t * m.secs)),
        pan: -0.25 + 0.5 * t,
    });
    cracks(&mut out, &mut c, 4_200.0 * up, m.by(900.0, 2_400.0), |t| {
        loud(t)
    });
    in_room(&mut out, 0.3, 0.12);
    out
}

// Lifted at the corner, carried over, laid down.
pub fn page(m: &Make) -> Stereo {
    let mut c = m.chance("page");
    let up = m.up() * c.within(0.94, 1.07);
    let shake = Wander::new(&mut c, m.secs, 36.0);
    let loud = |t: f32| 0.35 * swell((t / 0.3).min(1.0), 0.4, 1.0, 1.0) + swell(t, 0.55, 2.2, 2.0);
    let mut out = blow(m.len(), &mut c, 0.4, |t| Blow {
        hz: over(t, 0.55, [1_500.0, 3_300.0, 1_300.0]) * up,
        q: 0.62,
        loud: loud(t) * (0.78 + 0.4 * shake.at(t * m.secs)) * 0.8,
        pan: 0.5 - t,
    });
    cracks(&mut out, &mut c, 3_300.0 * up, m.by(700.0, 1_900.0), |t| {
        loud(t).min(1.0)
    });
    let mut lay = vec![0.0; (0.15 * SR) as usize];
    ring(&mut lay, 128.0 * up, 0.3, 0.02);
    ring(&mut lay, 310.0 * up, 0.16, 0.013);
    let mut f = Filter::low(2_400.0);
    for (i, v) in lay.iter_mut().enumerate() {
        *v += f.run(c.both()) * 0.7 * (-(i as f32) / (0.014 * SR)).exp() * smooth(i as f32 / 60.0);
    }
    out.add_mono(&lay, (0.72 * m.secs * SR) as usize, m.by(0.45, 0.8), -0.2);
    in_room(&mut out, 0.35, 0.14);
    out
}

// A felt tip: it sets down, runs with a dry sound that comes and goes with the hand, and lifts off.
pub fn marker(m: &Make) -> Stereo {
    let mut c = m.chance("marker");
    let up = m.up() * c.within(0.95, 1.06);
    let hand = Wander::new(&mut c, m.secs, 5.0);
    let grain = Wander::new(&mut c, m.secs, 74.0);
    let secs = m.secs;
    let press = |t: f32| smooth(t * secs / 0.05) * smooth((1.0 - t) * secs / 0.07);
    let loud = |t: f32| {
        let s = t * secs;
        press(t) * (0.72 + 0.26 * hand.at(s)) * (0.75 + 0.3 * grain.at(s))
    };
    let pan = |t: f32| -0.3 + 0.6 * t;
    let mut out = blow(m.len(), &mut c, 0.1, |t| Blow {
        hz: (2_300.0 + 500.0 * hand.at(t * secs + 0.4)) * up,
        q: 0.85,
        loud: loud(t),
        pan: pan(t),
    });
    let squeak = blow(m.len(), &mut c, 0.05, |t| Blow {
        hz: (1_720.0 + 260.0 * hand.at(t * secs)) * up,
        q: 9.0,
        loud: loud(t) * m.by(0.3, 1.0),
        pan: pan(t),
    });
    let body = blow(m.len(), &mut c, 0.1, |t| Blow {
        hz: 420.0 * up,
        q: 0.8,
        loud: loud(t) * 0.5,
        pan: pan(t),
    });
    out.add(&squeak, 0, 1.0);
    out.add(&body, 0, 1.0);
    let mut tap = vec![0.0; (0.06 * SR) as usize];
    ring(&mut tap, 340.0 * up, 0.22, 0.008);
    ring(&mut tap, 1_250.0 * up, 0.1, 0.004);
    out.add_mono(&tap, 0, 1.0, -0.3);
    in_room(&mut out, 0.25, 0.08);
    out
}
