use crate::sound::SR;

// The sine of a whole turn, for `turns` from 0 to 1 and beyond. Off by less than 0.0002.
#[inline]
pub fn sine(turns: f32) -> f32 {
    let t = turns - turns.floor();
    let x = if t < 0.25 {
        t
    } else if t < 0.75 {
        0.5 - t
    } else {
        t - 1.0
    } * std::f32::consts::TAU;
    let q = x * x;
    x * (1.0 + q * (-0.166_666_55 + q * (0.008_332_16 + q * -0.000_195_152_96)))
}

// The hertz of a note counted as in MIDI: 69 is the A at 440.
pub fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

pub fn cents(c: f32) -> f32 {
    2f32.powf(c / 1200.0)
}

// Rounds the corner of a wave where it jumps, so that nothing above the highest pitch folds back.
#[inline]
fn blep(t: f32, step: f32) -> f32 {
    if t < step {
        let x = t / step;
        x + x - x * x - 1.0
    } else if t > 1.0 - step {
        let x = (t - 1.0) / step;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Osc {
    at: f32,
    step: f32,
}

impl Osc {
    pub fn new(hz: f32, from: f32) -> Self {
        Self {
            at: from.rem_euclid(1.0),
            step: (hz / SR).min(0.45),
        }
    }

    pub fn tune(&mut self, hz: f32) {
        self.step = (hz / SR).min(0.45);
    }

    #[inline]
    fn go(&mut self) -> f32 {
        let at = self.at;
        self.at += self.step;
        if self.at >= 1.0 {
            self.at -= 1.0;
        }
        at
    }

    #[inline]
    pub fn sine(&mut self) -> f32 {
        sine(self.go())
    }

    // `push` moves the phase, in turns: one oscillator plays on another.
    #[inline]
    pub fn pushed(&mut self, push: f32) -> f32 {
        sine(self.go() + push)
    }

    #[inline]
    pub fn saw(&mut self) -> f32 {
        let step = self.step;
        let at = self.go();
        2.0 * at - 1.0 - blep(at, step)
    }

    #[inline]
    pub fn pulse(&mut self, width: f32) -> f32 {
        let step = self.step;
        let at = self.go();
        let other = if at + 1.0 - width >= 1.0 {
            at - width
        } else {
            at + 1.0 - width
        };
        (2.0 * at - 1.0 - blep(at, step)) - (2.0 * other - 1.0 - blep(other, step))
            + (1.0 - 2.0 * width)
    }

    #[inline]
    pub fn triangle(&mut self) -> f32 {
        let at = self.go();
        1.0 - 4.0 * (at - 0.5).abs()
    }
}
