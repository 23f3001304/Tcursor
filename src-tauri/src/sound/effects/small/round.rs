use crate::sound::dsp::curve::{falls, smooth};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::sine;
use crate::sound::effects::kit::{in_room, Make};
use crate::sound::SR;

// Air that closes in water: the smaller it gets, the higher it sounds.
fn drop(from: f32, rise: f32, fall: f32) -> Vec<f32> {
    let n = (fall * 8.0 * SR) as usize;
    let keep = falls(fall);
    let (mut loud, mut turns) = (1.0f32, 0.0f32);
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let v = sine(turns) + 0.12 * sine(turns * 2.0);
            turns = (turns + from * (1.0 + rise * t / fall) / SR) % 2.0;
            loud *= keep;
            v * loud * smooth(t / 0.0016)
        })
        .collect()
}

pub fn pop(m: &Make) -> Stereo {
    let mut c = m.chance("pop");
    let up = m.up() * c.within(0.94, 1.07);
    let mut out = Stereo::silent(m.len());
    out.add_mono(&drop(m.by(360.0, 430.0) * up, 0.62, 0.021), 0, 1.0, 0.0);
    out.add_mono(&drop(172.0 * up, 0.2, 0.017), 0, 0.5, 0.0);
    in_room(&mut out, 0.25, 0.14);
    out
}

pub fn bubble(m: &Make) -> Stereo {
    let mut c = m.chance("bubble");
    let up = m.up();
    let mut out = Stereo::silent(m.len());
    let n = 3 + c.below(3);
    let mut at = 0.0;
    for i in 0..n {
        let k = i as f32 / (n - 1) as f32;
        let from = (470.0 + 520.0 * k) * c.within(0.88, 1.14) * up;
        let x = drop(from, c.within(0.35, 0.8), c.within(0.016, 0.028));
        let pan = c.within(-0.3, 0.3);
        out.add_mono(&x, (at * SR) as usize, 0.6 + 0.4 * k, pan);
        at += c.within(0.05, 0.1) * (m.secs / 0.5).min(1.6);
    }
    in_room(&mut out, 0.35, 0.2);
    out
}
