use crate::sound::dsp::curve::falls;
use crate::sound::dsp::stereo::Stereo;

const AHEAD: usize = 96;
const TAPS: usize = 12;
const LEAVE_SECS: f32 = 0.09;

// What lies between the samples, at a quarter, a half and three quarters of the way.
fn between() -> [[f32; TAPS]; 3] {
    std::array::from_fn(|p| {
        let shift = (p + 1) as f32 / 4.0;
        let mut row: [f32; TAPS] = std::array::from_fn(|k| {
            let x = k as f32 - (TAPS / 2 - 1) as f32 - shift;
            let w = (std::f32::consts::PI * x / (TAPS + 2) as f32).cos();
            let a = std::f32::consts::PI * x;
            a.sin() / a * w * w
        });
        let sum: f32 = row.iter().sum();
        row.iter_mut().for_each(|v| *v /= sum);
        row
    })
}

// The highest point of the wave itself, which can lie between two samples.
fn tops(x: &[f32], near: f32, out: &mut [f32]) {
    let rows = between();
    for i in 0..x.len() {
        let here = x[i].abs();
        out[i] = out[i].max(here);
        if here < near || i + 1 < TAPS / 2 || i + TAPS / 2 >= x.len() {
            continue;
        }
        let part = &x[i + 1 - TAPS / 2..i + 1 + TAPS / 2];
        for row in &rows {
            let v: f32 = row.iter().zip(part).map(|(a, b)| a * b).sum();
            out[i] = out[i].max(v.abs());
        }
    }
}

pub fn true_peak(x: &Stereo) -> f32 {
    let mut out = vec![0.0; x.len()];
    let near = x.peak() * 0.5;
    tops(&x.l, near, &mut out);
    tops(&x.r, near, &mut out);
    out.into_iter().fold(0.0, f32::max)
}

// Keeps the wave under `most`, also between the samples. It turns down before a peak comes, not at it.
pub fn limit(x: &mut Stereo, most: f32) {
    let n = x.len();
    let mut top = vec![0.0; n];
    tops(&x.l, most * 0.6, &mut top);
    tops(&x.r, most * 0.6, &mut top);
    if top.iter().all(|t| *t <= most) {
        return;
    }
    let mut need: Vec<f32> = top.iter().map(|t| (most / t.max(1e-9)).min(1.0)).collect();
    lowest_ahead(&mut need, AHEAD);
    let back = 1.0 - falls(LEAVE_SECS);
    let mut now = 1.0f32;
    for g in &mut need {
        now = (now + (1.0 - now) * back).min(*g);
        *g = now;
    }
    let mut sum = AHEAD as f32;
    let mut past = std::collections::VecDeque::from(vec![1.0f32; AHEAD]);
    for i in 0..n {
        sum += need[i] - past.pop_front().unwrap_or(1.0);
        past.push_back(need[i]);
        let g = (sum / AHEAD as f32).min(1.0);
        x.l[i] *= g;
        x.r[i] *= g;
    }
}

// INVARIANT: each value becomes the lowest of itself and the next `ahead` ones. The mean of the last `ahead`
// of those is then never above what the present sample needs.
fn lowest_ahead(v: &mut [f32], ahead: usize) {
    let mut line: std::collections::VecDeque<(usize, f32)> = Default::default();
    for i in (0..v.len()).rev() {
        let x = v[i];
        while line.back().is_some_and(|b| b.1 >= x) {
            line.pop_back();
        }
        line.push_back((i, x));
        while line.front().is_some_and(|f| f.0 > i + ahead) {
            line.pop_front();
        }
        v[i] = line.front().map_or(x, |f| f.1);
    }
}
