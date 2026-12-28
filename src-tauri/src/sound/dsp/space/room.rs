use crate::sound::dsp::filter::{quiet, Filter};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::sine;
use crate::sound::SR;

const LINES: usize = 8;
const MASK: usize = 16_383;
// Lengths without a common beat, in samples for size 1.
const LONG: [f32; LINES] = [
    1_559.0, 1_867.0, 2_251.0, 2_609.0, 3_023.0, 3_511.0, 4_019.0, 4_657.0,
];
const SPREAD: [[usize; 4]; 2] = [[142, 107, 379, 277], [151, 113, 389, 269]];
const SWAY: f32 = 9.0;

// A room that answers. `secs` is the time until it is 60 dB softer, `dark` how early the highs are gone (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub secs: f32,
    pub size: f32,
    pub dark: f32,
    pub before: f32,
    pub low_cut: f32,
}

struct Line {
    buf: Vec<f32>,
    at: usize,
}

impl Line {
    fn new() -> Self {
        Self {
            buf: vec![0.0; MASK + 1],
            at: 0,
        }
    }

    #[inline]
    fn put(&mut self, v: f32) {
        self.buf[self.at & MASK] = v;
        self.at = self.at.wrapping_add(1);
    }

    #[inline]
    fn get(&self, back: usize) -> f32 {
        self.buf[self.at.wrapping_sub(back) & MASK]
    }

    #[inline]
    fn between(&self, back: f32) -> f32 {
        let whole = back as usize;
        let part = back - whole as f32;
        let (a, b) = (self.get(whole), self.get(whole + 1));
        a + (b - a) * part
    }
}

struct Smear {
    line: Line,
    long: usize,
}

impl Smear {
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let old = self.line.get(self.long);
        let v = quiet(x - 0.62 * old);
        self.line.put(v);
        old + 0.62 * v
    }
}

impl Room {
    // Only what the room answers, without the sound itself. It rings on for as long as `x` has room for it.
    pub fn answer(&self, x: &Stereo) -> Stereo {
        let n = x.len();
        let mut out = Stereo::silent(n);
        let long = LONG.map(|l| l * self.size);
        let keep = long.map(|l| 10f32.powf(-3.0 * l / (self.secs * SR)));
        let soft = (1.0 - self.dark.clamp(0.0, 0.95)).powi(2) * 0.9 + 0.05;
        let mut lines: Vec<Line> = (0..LINES).map(|_| Line::new()).collect();
        let mut last = [0.0f32; LINES];
        let mut smears = SPREAD.map(|side| {
            side.map(|l| Smear {
                line: Line::new(),
                long: l,
            })
        });
        let mut cut = [Filter::high(self.low_cut), Filter::high(self.low_cut)];
        let before = (self.before * SR) as usize;
        let sway = |i: usize, k: usize| {
            let turns = i as f32 / SR * (0.31 + 0.07 * k as f32) + k as f32 * 0.27;
            SWAY * sine(turns)
        };
        let mut from: [f32; LINES] = std::array::from_fn(|k| sway(0, k));
        let mut by = [0.0f32; LINES];
        for i in 0..n {
            if i % 32 == 0 {
                for k in 0..LINES {
                    let now = from[k] + by[k] * 32.0 * (i > 0) as u8 as f32;
                    from[k] = now;
                    by[k] = (sway(i + 32, k) - now) / 32.0;
                }
            }
            let part = (i % 32) as f32;
            let (mut a, mut b) = (0.0, 0.0);
            if i >= before {
                (a, b) = (cut[0].run(x.l[i - before]), cut[1].run(x.r[i - before]));
            }
            for s in &mut smears[0] {
                a = s.run(a);
            }
            for s in &mut smears[1] {
                b = s.run(b);
            }
            let mut got = [0.0f32; LINES];
            let mut sum = 0.0;
            for k in 0..LINES {
                let v = lines[k].between(long[k] + SWAY + from[k] + by[k] * part);
                last[k] = quiet(last[k] + soft * (v - last[k]));
                got[k] = last[k] * keep[k];
                sum += got[k];
            }
            sum *= 2.0 / LINES as f32;
            for k in 0..LINES {
                let into = if k % 2 == 0 { a } else { b };
                lines[k].put(quiet(into * 0.35 + got[k] - sum));
            }
            out.l[i] = got[0] - got[3] + got[4] - got[7] + 0.6 * (got[2] - got[5]);
            out.r[i] = got[1] - got[2] + got[5] - got[6] + 0.6 * (got[3] - got[4]);
        }
        out
    }
}
