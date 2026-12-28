use crate::sound::dsp::curve::{falls, smooth};
use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::level::press::soft;
use crate::sound::dsp::space::room::Room;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::ring::{ring, Drop};
use crate::sound::effects::kit::{let_go, Make};

// A short burst of noise under `hz`: the skin, the felt, the hand.
fn thump(m: &Make, name: &str, n: usize, hz: f32, fall: f32) -> Vec<f32> {
    let mut c = m.chance(name);
    let mut f = [Filter::low(hz), Filter::low(hz)];
    let keep = falls(fall);
    let mut loud = 1.0;
    (0..n)
        .map(|i| {
            loud *= keep;
            let v = f[0].run(c.both());
            f[1].run(v) * loud * smooth(i as f32 / 40.0)
        })
        .collect()
}

fn finish(dry: Vec<f32>, wet: f32, room: Room) -> Stereo {
    let mut out = Stereo::from_mono(&dry, 0.0);
    let answer = room.answer(&out);
    out.add(&answer, 0, wet);
    let_go(&mut out, 0.25);
    out
}

fn hall(secs: f32, dark: f32) -> Room {
    Room {
        secs,
        size: 1.25,
        dark,
        before: 0.018,
        low_cut: 70.0,
    }
}

pub fn sub_drop(m: &Make) -> Stereo {
    let up = m.up();
    let d = Drop {
        from: 118.0 * up,
        to: 31.0 * up,
        sink: m.secs * 0.26,
        rise: 0.014,
        fall: m.secs * 0.42,
        drive: m.by(1.3, 3.2),
    };
    let mut dry = d.play(m.len());
    let click = thump(m, "sub", m.len(), 320.0, 0.03);
    dry.iter_mut().zip(click).for_each(|(a, b)| *a += b * 0.5);
    finish(dry, 0.1, hall(1.2, 0.8))
}

pub fn low(m: &Make) -> Stereo {
    let up = m.up() * m.chance("low-hit").within(0.95, 1.06);
    let n = m.len();
    let deep = Drop {
        from: 112.0 * up,
        to: 50.0 * up,
        sink: 0.055,
        rise: 0.003,
        fall: 0.27,
        drive: m.by(1.7, 3.6),
    };
    let mut dry = deep.play(n);
    let felt = thump(m, "low-felt", n, m.by(260.0, 620.0), 0.035);
    dry.iter_mut().zip(felt).for_each(|(a, b)| *a += b * 1.6);
    ring(&mut dry, 131.0 * up, 0.26, 0.12);
    ring(&mut dry, 197.0 * up, 0.13, 0.08);
    finish(dry, 0.32, hall(1.5, 0.72))
}

pub fn gentle(m: &Make) -> Stereo {
    let up = m.up() * m.chance("soft-hit").within(0.96, 1.05);
    let n = m.len();
    let mut dry = thump(m, "soft-felt", n, m.by(420.0, 900.0), 0.022);
    dry.iter_mut().for_each(|v| *v *= 1.3);
    for (hz, amp, secs) in [
        (98.0, 0.5, 0.2),
        (196.0, 0.24, 0.13),
        (294.5, 0.1, 0.09),
        (523.0, 0.04, 0.05),
    ] {
        ring(&mut dry, hz * up, amp, secs);
    }
    finish(dry, 0.42, hall(1.1, 0.6))
}

pub fn impact(m: &Make) -> Stereo {
    let mut c = m.chance("impact");
    let up = m.up() * c.within(0.94, 1.06);
    let n = m.len();
    let deep = Drop {
        from: 150.0 * up,
        to: 36.0 * up,
        sink: 0.09,
        rise: 0.002,
        fall: 0.62,
        drive: m.by(2.0, 4.5),
    };
    let mut dry = deep.play(n);
    let crack = thump(m, "crack", n, m.by(1_800.0, 4_200.0), 0.05);
    let skin = thump(m, "skin", n, 340.0, 0.12);
    for i in 0..n {
        dry[i] = soft((dry[i] + crack[i] * m.by(0.5, 1.1) + skin[i] * 1.8) * 1.2);
    }
    for _ in 0..16 {
        let hz = 74.0 * 12f32.powf(c.unit()) * up;
        ring(&mut dry, hz, c.within(0.012, 0.035), c.within(0.3, 0.9));
    }
    Filter::new(Shape::HighShelf {
        hz: 5_000.0,
        db: -4.0,
    })
    .all(&mut dry);
    finish(dry, m.by(0.45, 0.75), hall(m.secs.max(1.4), 0.6))
}
