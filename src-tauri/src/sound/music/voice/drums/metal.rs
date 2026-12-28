use super::{Hit, Kit};
use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::curve::{falls, smooth};
use crate::sound::dsp::filter::{through, Filter, Shape};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::Osc;
use crate::sound::dsp::tone::ring::ring;
use crate::sound::SR;

// Six square waves that share no overtone: together they are metal.
const METAL: [f32; 6] = [2.0, 3.0, 4.16, 5.43, 6.79, 8.21];

pub fn hat(h: &Hit, open: bool) -> Stereo {
    let mut c = h.chance(if open { "open" } else { "hat" });
    let (hz, top, metal) = match h.kit {
        Kit::Dusty => (6_400.0, 9_500.0, 0.3),
        Kit::Light => (8_200.0, 15_000.0, 0.25),
        _ => (7_600.0, 14_000.0, 0.34),
    };
    let fall = if open { 0.13 } else { 0.021 + 0.019 * h.loud } * c.within(0.9, 1.12);
    let mut out = Stereo::secs(fall * 7.5);
    let mut bells: Vec<Osc> = METAL
        .iter()
        .map(|m| Osc::new(m * 213.0 * c.within(0.99, 1.01), c.unit()))
        .collect();
    let ring: Vec<f32> = (0..out.len())
        .map(|_| bells.iter_mut().map(|b| b.pulse(0.5)).sum::<f32>() * metal / 3.0)
        .collect();
    let keep = falls(fall);
    for side in [&mut out.l, &mut out.r] {
        let mut high = [Filter::high(hz), Filter::high(hz * 0.9)];
        let mut low = Filter::low(top);
        let mut loud = 1.0;
        for (i, v) in side.iter_mut().enumerate() {
            loud *= keep;
            let x = through(&mut high, ring[i] + c.both() * 0.55);
            *v = low.run(x) * loud * smooth(i as f32 / 26.0);
        }
    }
    out
}

pub fn shaker(h: &Hit) -> Stereo {
    let mut c = h.chance("shaker");
    let rise = 0.016 + 0.014 * (1.0 - h.loud);
    let mut out = Stereo::secs(0.13);
    for side in [&mut out.l, &mut out.r] {
        let mut f = [
            Filter::new(Shape::Band {
                hz: 6_300.0,
                q: 0.9,
            }),
            Filter::new(Shape::High {
                hz: 3_600.0,
                q: 0.7,
            }),
        ];
        for (i, v) in side.iter_mut().enumerate() {
            let t = i as f32 / SR;
            let g = if t < rise {
                smooth(t / rise)
            } else {
                (-(t - rise) / 0.02).exp()
            };
            *v = through(&mut f, c.both()) * g * 1.2;
        }
    }
    out
}

fn jingles(out: &mut Stereo, c: &mut Chance, n: usize, (lo, hi): (f32, f32), loud: f32, secs: f32) {
    for side in [&mut out.l, &mut out.r] {
        for _ in 0..n {
            let hz = lo * (hi / lo).powf(c.unit());
            ring(
                side,
                hz,
                loud * c.within(0.4, 1.0),
                secs * c.within(0.5, 1.3),
            );
        }
    }
}

pub fn tambourine(h: &Hit) -> Stereo {
    let mut c = h.chance("tambourine");
    let mut out = Stereo::secs(0.3);
    jingles(&mut out, &mut c, 14, (5_200.0, 13_500.0), 0.07, 0.045);
    let dust = shaker(h);
    out.add(&dust, 0, 0.5);
    out
}

fn fade(out: &mut Stereo, secs: f32) {
    let n = (secs * SR) as usize;
    for side in [&mut out.l, &mut out.r] {
        for (i, v) in side.iter_mut().rev().take(n).enumerate() {
            *v *= smooth(i as f32 / n as f32);
        }
    }
}

pub fn crash(h: &Hit) -> Stereo {
    let mut c = h.chance("crash");
    let mut out = Stereo::secs(2.8);
    jingles(&mut out, &mut c, 46, (900.0, 12_500.0), 0.017, 0.55);
    for side in [&mut out.l, &mut out.r] {
        let mut f = [Filter::high(2_800.0), Filter::low(11_000.0)];
        for (i, v) in side.iter_mut().enumerate() {
            let t = i as f32 / SR;
            let g = 0.3 * (-t / 0.42).exp() + 0.35 * (-t / 0.05).exp();
            *v += through(&mut f, c.both()) * g * smooth(t / 0.003);
        }
    }
    fade(&mut out, 0.8);
    out
}

pub fn wood(h: &Hit) -> Stereo {
    let mut c = h.chance("wood");
    let hz = [890.0, 1_190.0, 1_020.0, 760.0][h.take as usize % 4] * c.within(0.99, 1.01);
    let mut x = vec![0.0; (0.2 * SR) as usize];
    for (times, loud, secs) in [(1.0, 0.7, 0.024), (2.71, 0.2, 0.01), (0.5, 0.15, 0.014)] {
        ring(&mut x, hz * times, loud, secs);
    }
    Stereo::from_mono(&x, 0.0)
}

// The small wheel of a watch, now one side and now the other.
pub fn clock(h: &Hit) -> Stereo {
    let mut c = h.chance("clock");
    let k = if h.take % 2 == 0 { 1.0 } else { 0.84 } * c.within(0.99, 1.01);
    let mut x = vec![0.0; (0.08 * SR) as usize];
    for (hz, loud, secs) in [
        (3_150.0, 0.4, 0.005),
        (4_870.0, 0.26, 0.004),
        (1_260.0, 0.3, 0.007),
    ] {
        ring(&mut x, hz * k, loud, secs);
    }
    Stereo::from_mono(&x, 0.0)
}
