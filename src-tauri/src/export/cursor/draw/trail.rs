use std::collections::VecDeque;

pub const TRAIL_MS: f32 = 100.0;

const MOST: f32 = 40.0;
const STRENGTH: f32 = 0.5;

// How wide a pointer is, as a share of its height.
const GIRTH: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    ms: f32,
    x: f32,
    y: f32,
}

// Where the pointer has been in the last tenth of a second.
#[derive(Clone, Debug, Default)]
pub struct Trail(VecDeque<Spot>);

impl Trail {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn reach(&mut self, ms: u32, (x, y): (f32, f32)) {
        let ms = ms as f32;
        self.0.retain(|s| s.ms < ms);
        self.0.push_back(Spot { ms, x, y });
        while self.0.get(1).is_some_and(|s| ms - s.ms >= TRAIL_MS) {
            self.0.pop_front();
        }
    }

    pub fn head(&self) -> Option<(f32, f32)> {
        self.0.back().map(|s| (s.x, s.y))
    }

    // The copies that draw the streak, the oldest first. They sit so close that they read as one
    // stroke, and each is so faint that together they reach the same darkness at any spacing.
    pub fn smear(&self, size_px: f32, blur: f32) -> Vec<((f32, f32), f32)> {
        let Some(head) = self.0.back().filter(|_| blur > 0.0) else {
            return Vec::new();
        };
        let legs = || {
            let older = self.0.iter().rev().skip(1);
            self.0.iter().rev().zip(older).map(|(a, b)| {
                let long = (a.x - b.x).hypot(a.y - b.y);
                (a, b, long)
            })
        };
        let whole: f32 = legs().map(|(.., long)| long).sum();
        let gap = (size_px * 0.08).max(whole / MOST).max(1.5);
        let share = gap / (size_px * GIRTH).max(gap);
        let (mut out, mut done, mut next) = (Vec::new(), 0.0, gap);
        for (a, b, long) in legs() {
            while next <= done + long {
                let f = (next - done) / long;
                let mix = |p: f32, q: f32| p + (q - p) * f;
                let left = 1.0 - (head.ms - mix(a.ms, b.ms)) / TRAIL_MS;
                if left > 0.0 {
                    let dark = blur.min(1.0) * STRENGTH * left;
                    let alpha = 1.0 - (1.0 - dark).powf(share);
                    out.push(((mix(a.x, b.x), mix(a.y, b.y)), alpha));
                }
                next += gap;
            }
            done += long;
        }
        out.reverse();
        out
    }
}

#[cfg(test)]
#[path = "trail_tests.rs"]
mod tests;
