use crate::sound::dsp::curve::{along, falls, smooth};
use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::stereo::{sides, Stereo};
use crate::sound::dsp::tone::osc::{cents, Osc};
use crate::sound::dsp::tone::ring::ring;
use crate::sound::effects::kit::{blow, in_room, Blow, Make};
use crate::sound::SR;

// How much of the length is the way up. The rest is what the room keeps.
pub const TOP: f32 = 0.86;
const CUT_SECS: f32 = 0.012;

fn up_to(t: f32) -> f32 {
    if t < TOP {
        t / TOP
    } else {
        1.0
    }
}

// INVARIANT: the way up ends at once at `TOP`: what comes next starts there.
fn stop(t: f32, secs: f32) -> f32 {
    1.0 - smooth((t - TOP) * secs / CUT_SECS)
}

pub fn riser(m: &Make) -> Stereo {
    let mut c = m.chance("riser");
    let up = m.up();
    let secs = m.secs;
    let mut out = blow(m.len(), &mut c, 0.5, |t| {
        let k = up_to(t);
        Blow {
            hz: 260.0 * up * 26f32.powf(k),
            q: 0.8 + 0.7 * k,
            loud: k.powf(2.1) * stop(t, secs) * m.by(0.45, 0.8),
            pan: 0.0,
        }
    });
    let root = 110.0 * up * [1.0, 1.122, 0.944][c.below(3)];
    for (i, times) in [1.0, 1.5, 2.0, 1.0, 1.5, 2.0].into_iter().enumerate() {
        let off = cents(c.within(-9.0, 9.0));
        let mut o = Osc::new(root, c.unit());
        let mut f = Filter::low(300.0);
        let (a, b) = sides(if i % 2 == 0 { -0.7 } else { 0.7 });
        let mut k_now = 0.0;
        along(
            m.len(),
            |t| t / secs,
            |i, t| {
                let k = up_to(t);
                if i % 16 == 0 {
                    k_now = k;
                    o.tune(root * times * off * 2f32.powf(k * k));
                    f.turn(Shape::Low {
                        hz: 240.0 * 24f32.powf(k),
                        q: 1.1,
                    });
                }
                let beat =
                    0.72 + 0.28 * crate::sound::dsp::tone::osc::sine(3.0 * k * k * secs * 2.0);
                let v = f.run(o.saw()) * 0.11 * k_now.powf(1.7) * beat * stop(t, secs);
                out.l[i] += v * a;
                out.r[i] += v * b;
            },
        );
    }
    in_room(&mut out, 1.6, 0.4);
    out
}

// A cymbal and a chord that were struck and are played backwards.
pub fn reverse(m: &Make) -> Stereo {
    let mut c = m.chance("reverse");
    let long = ((m.secs * TOP) * SR) as usize;
    let mut back = Stereo::silent(long);
    let up = m.up();
    let fall = m.secs * TOP * 0.27;
    for side in [&mut back.l, &mut back.r] {
        for _ in 0..70 {
            let hz = 420.0 * 28f32.powf(c.unit()) * up;
            ring(side, hz, c.within(0.008, 0.02), fall * c.within(0.5, 1.2));
        }
        let mut f = Filter::high(m.by(2_600.0, 1_500.0));
        let (keep, mut loud) = (falls(fall * 0.8), 0.16);
        for v in side.iter_mut() {
            *v += f.run(c.both()) * loud;
            loud *= keep;
        }
    }
    let root = 220.0 * up;
    for (times, pan) in [(1.0, -0.4), (1.5, 0.4), (2.0, -0.2), (3.0, 0.3)] {
        let mut x = vec![0.0; long];
        ring(&mut x, root * times, 0.07 / times, fall * 1.2);
        back.add_mono(&x, 0, 1.0, pan);
    }
    back.l.reverse();
    back.r.reverse();
    let mut out = Stereo::silent(m.len());
    out.add(&back, 0, 1.0);
    let n = (CUT_SECS * SR) as usize;
    for side in [&mut out.l, &mut out.r] {
        for i in 0..n.min(long) {
            side[long - 1 - i] *= smooth(i as f32 / n as f32);
        }
    }
    in_room(&mut out, 1.4, 0.35);
    out
}
