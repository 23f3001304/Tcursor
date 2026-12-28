use super::Window;
use rayon::prelude::*;

// The halo is worked out in squares of this many pixels.
pub const CELL: usize = 8;
// How wide its three parts are, as shares of the short side, and how strong.
const PARTS: [[f32; 2]; 3] = [[0.010, 0.42], [0.032, 0.34], [0.085, 0.30]];

// The light that shining things throw around them, in cells of the picture.
pub struct Halo {
    size: [usize; 2],
    light: Vec<[f32; 3]>,
}

impl Halo {
    pub fn new(w: usize, h: usize) -> Halo {
        let size = [w.div_ceil(CELL), h.div_ceil(CELL)];
        Halo {
            size,
            light: vec![[0.0; 3]; size[0] * size[1]],
        }
    }

    // Takes the light of a tile, whose first cell is `at`.
    pub fn put(&mut self, cells: &[[f32; 3]], wide: usize, at: [usize; 2]) {
        for (i, c) in cells.iter().enumerate() {
            let (x, y) = (at[0] + i % wide, at[1] + i / wide);
            if x < self.size[0] && y < self.size[1] {
                let own = &mut self.light[y * self.size[0] + x];
                (0..3).for_each(|i| own[i] += c[i]);
            }
        }
    }

    fn spread(&self, wide: f32) -> Vec<[f32; 3]> {
        let reach = (wide * 2.6).ceil().max(1.0) as i64;
        let bell = |i: i64| (-(i * i) as f32 / (2.0 * wide * wide).max(1e-3)).exp();
        let all: f32 = (-reach..=reach).map(bell).sum();
        let bells: Vec<f32> = (-reach..=reach).map(|i| bell(i) / all).collect();
        let [w, h] = self.size;
        let one = |from: &[[f32; 3]], x: i64, y: i64, dx: i64, dy: i64| {
            let mut c = [0.0f32; 3];
            for (k, i) in bells.iter().zip(-reach..=reach) {
                let (x, y) = (x + dx * i, y + dy * i);
                if x >= 0 && y >= 0 && x < w as i64 && y < h as i64 {
                    let p = from[y as usize * w + x as usize];
                    (0..3).for_each(|i| c[i] += p[i] * k);
                }
            }
            c
        };
        let all = 0..w * h;
        let at = |i: usize| ((i % w) as i64, (i / w) as i64);
        let across: Vec<[f32; 3]> = all
            .clone()
            .into_par_iter()
            .map(|i| one(&self.light, at(i).0, at(i).1, 1, 0))
            .collect();
        all.into_par_iter()
            .map(|i| one(&across, at(i).0, at(i).1, 0, 1))
            .collect()
    }

    // Lays the halo over the picture. Towards the border it goes out, so that it is never cut off.
    pub fn over(&self, out: &mut [u8], w: usize, window: Window) {
        let short = window.of[0].min(window.of[1]) as f32;
        let mut light = vec![[0.0f32; 3]; self.light.len()];
        for [wide, k] in PARTS {
            let part = self.spread(wide * short / CELL as f32);
            for (l, p) in light.iter_mut().zip(part) {
                (0..3).for_each(|i| l[i] += p[i] * k);
            }
        }
        let [gw, gh] = self.size;
        let find = |v: usize, n: usize| {
            let v = ((v as f32 + 0.5) / CELL as f32 - 0.5).clamp(0.0, (n - 1) as f32);
            (v as usize, (v as usize + 1).min(n - 1), v.fract())
        };
        out.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
            let (y0, y1, fy) = find(y, gh);
            for (x, p) in row.chunks_exact_mut(4).enumerate() {
                let (x0, x1, fx) = find(x, gw);
                let get = |x: usize, y: usize, i: usize| light[y * gw + x][i];
                let fade = window.border([x, y]);
                let c = [0, 1, 2].map(|i| {
                    let a = get(x0, y0, i) + (get(x1, y0, i) - get(x0, y0, i)) * fx;
                    let b = get(x0, y1, i) + (get(x1, y1, i) - get(x0, y1, i)) * fx;
                    ((a + (b - a) * fy) * fade).clamp(0.0, 1.0)
                });
                let most = c[0].max(c[1]).max(c[2]);
                if most < 1.0 / 512.0 {
                    continue;
                }
                let own = grain(x, y);
                for (i, v) in [c[0], c[1], c[2], most].iter().enumerate() {
                    p[i] = (p[i] as f32 * (1.0 - v) + 255.0 * v + own) as u8;
                }
            }
        });
    }
}

// Slow changes would show steps in 8 bit, so each pixel rounds in its own way, always the same.
pub fn grain(x: usize, y: usize) -> f32 {
    ((0.067_110_56 * x as f32 + 0.005_837_15 * y as f32).fract() * 52.982_918).fract()
}

// 1 inside the picture, down to 0 at its border.
pub fn border(at: [usize; 2], size: [usize; 2]) -> f32 {
    let reach = size[0].min(size[1]) as f32 * 0.11;
    let near = [0, 1].map(|i| at[i].min(size[i].saturating_sub(1 + at[i])) as f32 + 0.5);
    let one = |v: f32| {
        let t = (v / reach.max(1.0)).min(1.0);
        t * t * (3.0 - 2.0 * t)
    };
    one(near[0]) * one(near[1])
}
