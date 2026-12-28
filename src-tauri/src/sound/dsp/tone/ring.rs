use super::osc::sine;
use crate::sound::dsp::curve::{falls, smooth};
use crate::sound::dsp::level::press::soft;
use crate::sound::SR;

// Adds something that was struck: a tone at `hz` that falls to a third in `secs`. It begins at zero.
pub fn ring(out: &mut [f32], hz: f32, amp: f32, secs: f32) {
    if hz >= SR * 0.46 || amp.abs() < 1e-5 {
        return;
    }
    let turn = hz / SR * std::f32::consts::TAU;
    let fall = (-1.0 / (secs.max(1e-4) * SR)).exp();
    let (c, s) = (turn.cos() * fall, turn.sin() * fall);
    let n = out.len().min((secs * SR * 8.0) as usize);
    let (mut re, mut im) = (amp, 0.0f32);
    for v in &mut out[..n] {
        *v += im;
        (re, im) = (re * c - im * s, re * s + im * c);
    }
}

// Several at once: how high each is above `hz`, how loud, and how long it rings.
pub fn rings(out: &mut [f32], hz: f32, parts: &[(f32, f32, f32)]) {
    for &(times, amp, secs) in parts {
        ring(out, hz * times, amp, secs);
    }
}

// A tone that begins at `from` and sinks to `to` hertz. `sink` and `fall` are times to a third.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub from: f32,
    pub to: f32,
    pub sink: f32,
    pub rise: f32,
    pub fall: f32,
    pub drive: f32,
}

impl Drop {
    pub fn play(&self, n: usize) -> Vec<f32> {
        let (sink, fall) = (falls(self.sink), falls(self.fall));
        let rise = (self.rise * SR).max(1.0);
        let (mut over, mut loud, mut turns) = (self.from - self.to, 1.0f32, 0.0f32);
        (0..n)
            .map(|i| {
                let v = sine(turns);
                turns = (turns + (self.to + over) / SR).fract();
                over *= sink;
                let up = smooth(i as f32 / rise);
                loud *= fall;
                soft(v * up * loud * self.drive) / self.drive.max(1.0).sqrt()
            })
            .collect()
    }
}
