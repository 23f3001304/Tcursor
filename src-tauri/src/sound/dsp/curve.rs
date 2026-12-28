use crate::sound::SR;

pub const STEP: usize = 16;

// The factor per sample of something that falls to a third (1/e) in `secs`.
pub fn falls(secs: f32) -> f32 {
    (-1.0 / (secs.max(1e-5) * SR)).exp()
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

// How loud a held note is: up in `rise`, down to `hold` with `fall`, and away with `leave` after it is let go.
// `rise` is a whole time in seconds, the other two are the times to a third.
#[derive(Clone, Copy, Debug)]
pub struct Env {
    pub rise: f32,
    pub fall: f32,
    pub hold: f32,
    pub leave: f32,
}

impl Env {
    fn held(&self, t: f32) -> f32 {
        if t < self.rise {
            return smooth(t / self.rise);
        }
        self.hold + (1.0 - self.hold) * (-(t - self.rise) / self.fall).exp()
    }

    pub fn at(&self, t: f32, len: f32) -> f32 {
        if t < len {
            self.held(t)
        } else {
            self.held(len) * (-(t - len) / self.leave).exp()
        }
    }

    // Seconds until nothing is left to hear after `len`.
    pub fn tail(&self) -> f32 {
        self.leave * 7.0
    }
}

// Calls `each` for every sample with a value that `of` gives for a time in seconds. `of` is asked only every
// 16 samples and the way in between is straight.
#[inline]
pub fn along(n: usize, of: impl Fn(f32) -> f32, mut each: impl FnMut(usize, f32)) {
    let mut from = of(0.0);
    let mut i = 0;
    while i < n {
        let to = of((i + STEP) as f32 / SR);
        let by = (to - from) / STEP as f32;
        for k in 0..STEP.min(n - i) {
            each(i + k, from + by * k as f32);
        }
        from = to;
        i += STEP;
    }
}

// Lets the first and the last bit of a sound come and go, so that it neither starts nor ends with a click.
pub fn edges(x: &mut [f32], rise: f32, leave: f32) {
    let n = x.len();
    let (a, b) = ((rise * SR) as usize, (leave * SR) as usize);
    for i in 0..a.min(n) {
        x[i] *= smooth(i as f32 / a as f32);
    }
    for i in 0..b.min(n) {
        x[n - 1 - i] *= smooth(i as f32 / b as f32);
    }
}
