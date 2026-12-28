use super::Pixels;

// The part of a side that is given up so that the two ends can flow into each other.
const BAND: usize = 20;
// So many times rougher than its own surface a joint may be before it is seen.
const SEEN: f32 = 1.35;
// Light is looked at on a grid of so many cells, and spread in so many rounds.
const CELLS: usize = 48;
const ROUNDS: usize = 1500;

fn step(p: &Pixels, a: [usize; 2], b: [usize; 2]) -> f32 {
    let (a, b) = (p.at(a[0], a[1]), p.at(b[0], b[1]));
    (0..3).map(|k| a[k].abs_diff(b[k]) as f32).sum()
}

// Whether the right edge does not go on at the left one, or the lower one at the upper one.
pub(super) fn shows(p: &Pixels) -> bool {
    let (w, h) = (p.w, p.h);
    let mean = |n: usize, of: &dyn Fn(usize) -> f32| (0..n).map(of).sum::<f32>() / n as f32;
    let across = |x: usize| mean(h, &|y| step(p, [x, y], [(x + 1) % w, y]));
    let down = |y: usize| mean(w, &|x| step(p, [x, y], [x, (y + 1) % h]));
    let within = |n: usize, of: &dyn Fn(usize) -> f32| mean(16, &|i| of((2 * i + 1) * n / 34));
    let rough = |joint: f32, usual: f32| joint > usual * SEEN + 1.5;
    rough(across(w - 1), within(w, &across)) || rough(down(h - 1), within(h, &down))
}

// The last `band` columns laid over the first ones and faded, and the rest left as it is.
fn wrapped(p: &Pixels, band: usize) -> Pixels {
    let to = p.w - band;
    let mean: [f32; 3] = [0, 1, 2].map(|k| {
        let all = p.data.chunks_exact(4).map(|c| c[k] as f32);
        all.sum::<f32>() / (p.w * p.h) as f32
    });
    Pixels::new(to, p.h, |x, y| {
        let own = p.at(x, y);
        if x >= band {
            return own;
        }
        let end = p.at(to + x, y);
        let t = (x as f32 + 0.5) / band as f32;
        let t = t * t * (3.0 - 2.0 * t);
        // Two rough surfaces laid over each other come out smoother than either. This gives it back.
        let keep = (t * t + (1.0 - t) * (1.0 - t)).sqrt();
        let mix = |k: usize| {
            let v = own[k] as f32 * t + end[k] as f32 * (1.0 - t);
            (mean[k] + (v - mean[k]) / keep).round().clamp(0.0, 255.0) as u8
        };
        [mix(0), mix(1), mix(2), 255]
    })
}

fn turned(p: &Pixels) -> Pixels {
    Pixels::new(p.h, p.w, |x, y| p.at(y, x))
}

// INVARIANT: takes away only what makes the light differ between two opposite edges, and spreads it over the
// whole surface as smoothly as it can be. This is the "smooth part" of Moisan's periodic plus smooth image.
fn even(p: &Pixels) -> Pixels {
    let cell = p.small(CELLS);
    let (w, h) = (cell.w, cell.h);
    let lit = |x: usize, y: usize, k: usize| cell.at(x, y)[k] as f32;
    let spread = [0, 1, 2].map(|k| {
        let mut jump = vec![0.0; w * h];
        for y in 0..h {
            let d = lit(w - 1, y, k) - lit(0, y, k);
            jump[y * w] += d;
            jump[y * w + w - 1] -= d;
        }
        for x in 0..w {
            let d = lit(x, h - 1, k) - lit(x, 0, k);
            jump[x] += d;
            jump[(h - 1) * w + x] -= d;
        }
        let mut s = vec![0.0f32; w * h];
        for _ in 0..ROUNDS {
            for i in 0..w * h {
                let (x, y) = (i % w, i / w);
                let beside = s[y * w + (x + 1) % w]
                    + s[y * w + (x + w - 1) % w]
                    + s[(y + 1) % h * w + x]
                    + s[(y + h - 1) % h * w + x];
                s[i] = (beside - jump[i]) / 4.0;
            }
        }
        let mean = s.iter().sum::<f32>() / s.len() as f32;
        s.iter().map(|v| v - mean).collect::<Vec<f32>>()
    });
    let place = |v: usize, n: usize, cells: usize| {
        let at = (v as f32 + 0.5) / n as f32 * cells as f32 - 0.5;
        let lo = at.clamp(0.0, (cells - 1) as f32);
        (lo as usize, (lo as usize + 1).min(cells - 1), lo.fract())
    };
    Pixels::new(p.w, p.h, |x, y| {
        let ((x0, x1, u), (y0, y1, v)) = (place(x, p.w, w), place(y, p.h, h));
        let mut c = p.at(x, y);
        for (k, s) in spread.iter().enumerate() {
            let row = |y: usize| s[y * w + x0] * (1.0 - u) + s[y * w + x1] * u;
            let off = row(y0) * (1.0 - v) + row(y1) * v;
            c[k] = (c[k] as f32 - off).round().clamp(0.0, 255.0) as u8;
        }
        c
    })
}

// A surface that can be laid side by side. One that can already stays as it is.
pub fn joined(p: &Pixels) -> Pixels {
    if !shows(p) {
        return p.clone();
    }
    let across = wrapped(&even(p), p.w / BAND);
    turned(&wrapped(&turned(&across), p.h / BAND))
}
