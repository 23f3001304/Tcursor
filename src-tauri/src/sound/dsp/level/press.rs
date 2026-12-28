use crate::sound::dsp::curve::{falls, smooth, STEP};
use crate::sound::dsp::filter::{db, gain};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::SR;

// Gently full instead of cut off: what a tape or a valve does. Below 0.3 nothing is changed that can be heard.
#[inline]
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

pub fn drive(x: &mut Stereo, by: f32) {
    let back = 1.0 / by.max(1.0).powf(0.7);
    x.each(|v| soft(v * by) * back);
}

// Holds the loud moments of a group back a little, so that its parts sound like one thing.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub from_db: f32,
    pub ratio: f32,
    pub grab: f32,
    pub leave: f32,
}

impl Press {
    pub fn run(&self, x: &mut Stereo) {
        let n = x.len();
        let (grab, leave) = (
            falls(self.grab).powi(STEP as i32),
            falls(self.leave).powi(STEP as i32),
        );
        let mut heard = 0.0f32;
        let mut held = 0.0f32;
        let mut from = 1.0f32;
        let slow = falls(0.01).powi(STEP as i32);
        let mut i = 0;
        while i < n {
            let to = (i + STEP).min(n);
            let sum: f32 = (i..to).map(|k| x.l[k] * x.l[k] + x.r[k] * x.r[k]).sum();
            heard = sum / (2 * STEP) as f32 + slow * (heard - sum / (2 * STEP) as f32);
            let over = (db(heard.sqrt()) - self.from_db).max(0.0) * (1.0 - 1.0 / self.ratio);
            let by = if over > held { grab } else { leave };
            held = over + by * (held - over);
            let g = gain(-held);
            let step = (g - from) / STEP as f32;
            for k in i..to {
                let g = from + step * (k - i) as f32;
                x.l[k] *= g;
                x.r[k] *= g;
            }
            from = g;
            i = to;
        }
    }
}

// Makes room for every kick: `at` are the samples at which one starts, `much` how far down, from 0 to 1.
pub fn make_way(x: &mut Stereo, at: &[usize], much: f32, secs: f32) {
    let down = (0.004 * SR) as usize;
    let long = (secs * SR) as usize;
    let mut g = vec![1.0f32; x.len()];
    for &k in at {
        let from = k.saturating_sub(down);
        for i in from..(k + long).min(x.len()) {
            let v = if i < k {
                1.0 - much * (i - from) as f32 / down as f32
            } else {
                let t = (i - k) as f32 / long as f32;
                1.0 - much * (1.0 - smooth(t)).powf(1.4)
            };
            g[i] = g[i].min(v);
        }
    }
    for (i, g) in g.into_iter().enumerate() {
        x.l[i] *= g;
        x.r[i] *= g;
    }
}
