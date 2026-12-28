use crate::sound::dsp::space::echo::Echo;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::hz;
use crate::sound::dsp::tone::ring::{ring, rings};
use crate::sound::effects::kit::{in_room, let_go, Make};
use crate::sound::SR;

// How a glass rings when a nail touches it.
const GLASS: [(f32, f32, f32); 5] = [
    (1.0, 0.7, 0.62),
    (2.32, 0.3, 0.34),
    (4.25, 0.12, 0.17),
    (6.63, 0.05, 0.08),
    (9.38, 0.025, 0.04),
];

// A soft bell: the second and the third tone lie on the first, so that several of them make a clean chord.
const BELL: [(f32, f32, f32); 5] = [
    (1.0, 0.8, 0.38),
    (2.0, 0.22, 0.2),
    (3.0, 0.1, 0.11),
    (5.02, 0.04, 0.05),
    (0.5, 0.12, 0.16),
];

const DULL: [(f32, f32, f32); 4] = [
    (1.0, 0.8, 0.11),
    (2.0, 0.16, 0.06),
    (3.93, 0.12, 0.03),
    (0.5, 0.2, 0.09),
];

fn struck(hz: f32, parts: &[(f32, f32, f32)], secs: f32) -> Vec<f32> {
    let mut x = vec![0.0; (secs * SR) as usize];
    rings(&mut x, hz, parts);
    // The touch itself. Without it the tone comes out of nothing.
    ring(&mut x, 3_100.0, 0.05, 0.0015);
    for (i, v) in x.iter_mut().take(48).enumerate() {
        *v *= i as f32 / 48.0;
    }
    x
}

pub fn ping(m: &Make) -> Stereo {
    let mut c = m.chance("ping");
    let note = [88.0, 91.0, 86.0, 93.0][m.take as usize % 4] + m.pitch;
    let mut out = Stereo::silent(m.len());
    for (pan, loud) in [(-0.35, 0.7), (0.45, 0.25)] {
        let x = struck(hz(note) * c.within(0.9995, 1.0005), &GLASS, m.secs);
        out.add_mono(&x, 0, loud, pan);
    }
    in_room(&mut out, 1.8, m.by(0.3, 0.5));
    let_go(&mut out, 0.5);
    out
}

// Notes after one another: half tones above the first, and seconds from the start.
fn tune(
    m: &Make,
    first: f32,
    notes: &[(f32, f32)],
    parts: &[(f32, f32, f32)],
    room: f32,
) -> Stereo {
    let mut out = Stereo::silent(m.len());
    for (i, &(up, at)) in notes.iter().enumerate() {
        let x = struck(hz(first + up + m.pitch), parts, m.secs - at);
        let pan = if i % 2 == 0 { -0.18 } else { 0.18 };
        out.add_mono(&x, (at * SR) as usize, 0.75 + 0.25 * i as f32, pan);
    }
    in_room(&mut out, 1.3, room);
    let_go(&mut out, 0.4);
    out
}

pub fn success(m: &Make) -> Stereo {
    let way: &[(f32, f32)] = [
        &[(0.0, 0.0), (5.0, 0.11)][..],
        &[(0.0, 0.0), (4.0, 0.085), (7.0, 0.17)],
        &[(0.0, 0.0), (7.0, 0.12)],
        &[(0.0, 0.0), (2.0, 0.08), (7.0, 0.16)],
    ][m.take as usize % 4];
    tune(m, 79.0, way, &BELL, m.by(0.22, 0.4))
}

pub fn error(m: &Make) -> Stereo {
    let way: &[(f32, f32)] = [
        &[(0.0, 0.0), (-3.0, 0.13)][..],
        &[(0.0, 0.0), (-2.0, 0.13)],
        &[(0.0, 0.0), (0.0, 0.12)],
        &[(0.0, 0.0), (-5.0, 0.14)],
    ][m.take as usize % 4];
    tune(m, 58.0, way, &DULL, 0.16)
}

const FIVE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];

pub fn sparkle(m: &Make) -> Stereo {
    let mut c = m.chance("sparkle");
    let mut out = Stereo::silent(m.len());
    let n = m.by(9.0, 20.0) as usize;
    let room = m.secs * 0.55;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let step = (k * 7.0 + c.within(0.0, 5.0)) as usize;
        let note = 84.0 + FIVE[step % 5] + 12.0 * (step / 5) as f32 + m.pitch;
        let at = room * (k + c.within(-0.03, 0.05)).max(0.0);
        let loud = c.within(0.25, 1.0) * (1.0 - 0.45 * k);
        let x = struck(hz(note), &BELL[..3], m.secs - at);
        out.add_mono(&x, (at * SR) as usize, loud, c.within(-0.8, 0.8));
    }
    let echo = Echo {
        secs: 0.19,
        again: 0.35,
        low: 700.0,
        high: 6_500.0,
    };
    let more = echo.answer(&out);
    out.add(&more, 0, 0.35);
    in_room(&mut out, 1.9, 0.5);
    let_go(&mut out, 0.35);
    out
}
