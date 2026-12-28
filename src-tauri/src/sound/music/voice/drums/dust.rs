use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::curve::{falls, smooth};
use crate::sound::dsp::filter::{through, Filter};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::SR;

// Noise between two pitches that falls to a third in `fall`, added to what is there.
pub struct Dust {
    pub loud: f32,
    pub from: f32,
    pub to: f32,
    pub fall: f32,
    pub at: f32,
}

pub fn dust(out: &mut [f32], c: &mut Chance, d: &Dust) {
    let mut low = [Filter::low(d.to), Filter::low(d.to)];
    let mut high = Filter::high(d.from);
    let keep = falls(d.fall);
    let mut loud = d.loud;
    let from = ((d.at * SR) as usize).min(out.len());
    for (i, v) in out[from..].iter_mut().enumerate() {
        if loud < 1e-4 {
            break;
        }
        loud *= keep;
        let x = through(&mut low, high.run(c.both()));
        *v += x * loud * smooth(i as f32 / 20.0);
    }
}

pub fn end(x: &mut [f32], secs: f32) {
    let n = ((secs * SR) as usize).min(x.len());
    for (i, v) in x.iter_mut().rev().take(n).enumerate() {
        *v *= smooth(i as f32 / n as f32);
    }
}

// Noise that is not the same on both sides makes a drum wide without moving it.
pub fn wide(secs: f32, body: &[f32], c: &mut Chance, all: &[Dust]) -> Stereo {
    let mut out = Stereo::secs(secs);
    out.add_mono(body, 0, 1.0, 0.0);
    let mut both = vec![0.0; out.len()];
    for d in all {
        dust(&mut both, c, d);
    }
    out.add_mono(&both, 0, 0.72, 0.0);
    for side in [&mut out.l, &mut out.r] {
        let mut own = vec![0.0; side.len()];
        for d in all {
            dust(&mut own, c, d);
        }
        side.iter_mut().zip(&own).for_each(|(a, b)| *a += b * 0.6);
        end(side, 0.02);
    }
    out
}
