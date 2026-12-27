use super::space::{hold, smooth};
use std::f32::consts::TAU;

const FRAME: f32 = crate::export::render::OUT_STEP_MS / 1000.0;

// Time inside a block, in seconds. A story is written for `long` seconds: before `mid.0` things arrive,
// after `mid.1` they leave, and in between they rest. `t` runs through both ends at natural speed and
// stretches the rest; `run` is the real time since the start and drives movement that never ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub t: f32,
    pub run: f32,
    pub len: f32,
    pub long: f32,
}

impl Clock {
    pub fn new(run: f32, len: f32, long: f32, mid: (f32, f32)) -> Clock {
        let len = len.max(0.05);
        let run = run.clamp(0.0, len);
        let (come, go) = (mid.0, long - mid.1);
        let k = (len / (come + go).max(0.01)).min(1.0);
        let (left, rest) = (len - run, len - (come + go) * k);
        let t = if run < come * k {
            run / k
        } else if left < go * k {
            long - left / k
        } else if rest > 1e-3 {
            mid.0 + (run - come * k) / rest * (mid.1 - mid.0)
        } else {
            mid.1
        };
        Clock { t, run, len, long }
    }

    pub fn hold(&self, a: f32, b: f32, c: f32, d: f32) -> f32 {
        hold(self.t, a, b, c, d)
    }

    pub fn smooth(&self, a: f32, b: f32) -> f32 {
        smooth(self.t, a, b)
    }

    pub fn sway(&self, secs: f32, by: f32) -> f32 {
        by * (self.run / secs * TAU).sin()
    }

    pub fn part(&self) -> f32 {
        self.run / self.len
    }

    // The way of a change-over: its last frame is already the next clip and nothing else.
    pub fn through(&self) -> f32 {
        (self.run / (self.len - FRAME).max(FRAME)).min(1.0)
    }

    // A clock for travel, which has no rest to stretch. `t` would leap over it in a short block.
    fn now(&self) -> (f32, f32) {
        let spare = (self.len - self.long).max(0.0);
        (
            if spare > 0.0 {
                self.run
            } else {
                self.part() * self.long
            },
            spare,
        )
    }

    // 0 to 1 over the whole rest of the block, with a soft start and a soft stop.
    pub fn steady(&self, from: f32, to: f32) -> f32 {
        let (now, spare) = self.now();
        let to = to + spare;
        0.5 * smooth(now, from, to) + 0.5 * ((now - from) / (to - from)).clamp(0.0, 1.0)
    }

    // Steps through five screens, one after the other, about every `gap` seconds. The number of steps
    // is always a multiple of five, so the last one shows the window itself again.
    pub fn moves(&self, from: f32, to: f32, gap: f32, takes: f32) -> f32 {
        let (now, spare) = self.now();
        let span = to + spare - from;
        let n = 5 * (((span + gap) / (5.0 * gap)).round() as u32).max(1);
        let gap = span / (n - 1) as f32;
        (0..n)
            .map(|i| from + gap * i as f32)
            .map(|x| smooth(now, x, x + takes.min(gap * 1.2)))
            .sum()
    }

    // How often a movement of `secs` fits into the block, at least once.
    pub fn rounds(&self, secs: f32) -> f32 {
        (self.len / secs).round().max(1.0)
    }

    // 0 to 1 within the first and the last moments of the block.
    pub fn edge(&self, secs: f32) -> f32 {
        (self.run.min(self.len - self.run) / secs).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
