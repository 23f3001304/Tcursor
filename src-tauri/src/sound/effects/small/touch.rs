use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::curve::falls;
use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::ring::rings;
use crate::sound::effects::kit::{in_room, Make};
use crate::sound::SR;

const HAND: f32 = 0.004;

// The snap of something small and hard: a grain of noise and what it makes ring.
struct Snap {
    noise: f32,
    fall: f32,
    over: f32,
    parts: [(f32, f32, f32); 4],
}

fn snap(c: &mut Chance, up: f32, s: &Snap) -> Vec<f32> {
    let n = (0.12 * SR) as usize;
    let mut out = vec![0.0; n];
    let own = up * c.within(0.96, 1.04);
    rings(&mut out, own, &s.parts);
    let mut f = Filter::new(Shape::High { hz: s.over, q: 0.8 });
    let keep = falls(s.fall);
    let mut loud = s.noise;
    for (i, v) in out.iter_mut().enumerate() {
        loud *= keep;
        *v += f.run(c.both()) * loud * (i as f32 / 12.0).min(1.0);
    }
    out
}

fn room(m: &Make, mut out: Stereo) -> Stereo {
    in_room(&mut out, 0.22, m.by(0.1, 0.24));
    out
}

pub fn tick(m: &Make) -> Stereo {
    let mut c = m.chance("tick");
    let s = Snap {
        noise: 0.25,
        fall: 0.0012,
        over: 3_000.0,
        parts: [
            (2_150.0, 0.5, 0.007),
            (3_420.0, 0.26, 0.004),
            (5_300.0, 0.12, 0.0025),
            (820.0, 0.16, 0.009),
        ],
    };
    let mut out = Stereo::silent(m.len());
    out.add_mono(&snap(&mut c, m.up(), &s), 0, 1.0, 0.0);
    room(m, out)
}

fn button(down: bool, much: f32) -> Snap {
    let (hard, k) = if down { (1.0, 1.0) } else { (0.5, 1.22) };
    Snap {
        noise: 0.55 * hard * (0.5 + much),
        fall: 0.0011,
        over: 1_900.0 * k,
        parts: [
            (2_320.0 * k, 0.34 * hard, 0.0035),
            (4_150.0 * k, 0.22 * hard * (0.4 + much), 0.0022),
            (1_080.0 * k, 0.24 * hard, 0.005),
            (410.0, 0.3 * hard, 0.007),
        ],
    }
}

// Down and up again, as a finger does it.
pub fn click(m: &Make) -> Stereo {
    let mut c = m.chance("click");
    let mut out = Stereo::silent(m.len());
    let at = (HAND * SR) as usize;
    out.add_mono(
        &snap(&mut c, m.up(), &button(true, m.strength)),
        at,
        1.0,
        0.0,
    );
    let back = c.within(0.075, 0.105).min(m.secs * 0.6);
    let up = snap(&mut c, m.up(), &button(false, m.strength));
    out.add_mono(&up, at + (back * SR) as usize, 0.6, 0.05);
    room(m, out)
}

fn cap(big: bool, down: bool, much: f32) -> Snap {
    let (k, hard) = (if big { 0.72 } else { 1.0 }, if down { 1.0 } else { 0.36 });
    Snap {
        noise: 0.32 * hard * (0.4 + much),
        fall: 0.0025,
        over: 1_300.0 * k,
        parts: [
            (212.0 * k, 0.75 * hard, 0.017),
            (468.0 * k, 0.4 * hard, 0.011),
            (1_240.0 * k, 0.2 * hard, 0.006),
            (2_900.0 * k, 0.12 * hard * (0.4 + much), 0.003),
        ],
    }
}

fn press(out: &mut Stereo, c: &mut Chance, m: &Make, at: f32, big: bool, loud: f32) {
    let pan = if big { 0.0 } else { c.within(-0.32, 0.32) };
    let own = m.up() * c.within(0.9, 1.12);
    let down = snap(c, own, &cap(big, true, m.strength));
    out.add_mono(&down, (at * SR) as usize, loud, pan);
    let back = at + c.within(0.055, 0.1);
    let up = snap(c, own * 1.15, &cap(big, false, m.strength));
    out.add_mono(&up, (back * SR) as usize, loud, pan);
}

pub fn key(m: &Make) -> Stereo {
    let mut c = m.chance("key");
    let mut out = Stereo::silent(m.len());
    press(&mut out, &mut c, m, HAND, false, 1.0);
    room(m, out)
}

// Seconds between two keys of somebody who types well, and of the pause after a word.
const QUICK: (f32, f32) = (0.085, 0.16);
const PAUSE: (f32, f32) = (0.16, 0.34);

pub fn typing(m: &Make) -> Stereo {
    let mut c = m.chance("typing");
    let mut out = Stereo::silent(m.len());
    let (mut at, mut left) = (HAND, 2 + c.below(6));
    while at < m.secs - 0.12 {
        let space = left == 0;
        let loud = c.within(0.55, 1.0) * if space { 1.05 } else { 0.9 };
        press(&mut out, &mut c, m, at, space, loud);
        if space {
            left = 2 + c.below(7);
            at += c.within(PAUSE.0, PAUSE.1);
        } else {
            left -= 1;
            at += c.within(QUICK.0, QUICK.1);
        }
    }
    room(m, out)
}

// The mirror goes up, the curtain runs, the mirror comes down.
pub fn shutter(m: &Make) -> Stereo {
    let mut c = m.chance("shutter");
    let mut out = Stereo::silent(m.len());
    let clack = |k: f32, hard: f32| Snap {
        noise: 0.8 * hard,
        fall: 0.006,
        over: 1_500.0 * k,
        parts: [
            (188.0 * k, 0.5 * hard, 0.016),
            (1_350.0 * k, 0.3 * hard, 0.007),
            (2_480.0 * k, 0.26 * hard, 0.005),
            (5_100.0 * k, 0.16 * hard, 0.003),
        ],
    };
    let gap = c.within(0.052, 0.07);
    let first = snap(&mut c, m.up(), &clack(1.0, 1.0));
    out.add_mono(&first, (HAND * SR) as usize, 0.8, -0.1);
    let thin = snap(&mut c, m.up(), &clack(1.7, 0.45));
    out.add_mono(&thin, ((HAND + gap * 0.45) * SR) as usize, 0.7, 0.15);
    let last = snap(&mut c, m.up(), &clack(0.88, 1.0));
    out.add_mono(&last, ((HAND + gap) * SR) as usize, 1.0, 0.1);
    let mut whirr = Filter::band(3_300.0 * m.up(), 1.6);
    let from = (HAND * SR) as usize;
    for i in from..(from + (gap * SR) as usize).min(m.len()) {
        let v = whirr.run(c.both()) * 0.16;
        out.l[i] += v;
        out.r[i] += v;
    }
    room(m, out)
}
