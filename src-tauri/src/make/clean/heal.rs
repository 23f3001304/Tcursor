use super::Pixels;

// How far past the edge of the thing the painted place is taken, as a part of the width.
const PAST: usize = 110;
// The difference of light around the hole is spread over a grid of so many cells, in so many rounds.
const CELLS: usize = 64;
const ROUNDS: usize = 400;
// From here on something of the thing is there.
const SEEN: u8 = 6;

fn passed(
    of: &[f32],
    [w, h]: [usize; 2],
    r: usize,
    across: bool,
    f: impl Fn(&[f32]) -> f32,
) -> Vec<f32> {
    let mut line = Vec::with_capacity(2 * r + 1);
    let mut out = vec![0.0; w * h];
    for (i, o) in out.iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let (at, n) = if across { (x, w) } else { (y, h) };
        line.clear();
        for v in at.saturating_sub(r)..(at + r + 1).min(n) {
            line.push(of[if across { y * w + v } else { v * w + x }]);
        }
        *o = f(&line);
    }
    out
}

// How much of the painted place is taken at every pixel: all of it where the thing was and a little beyond,
// and from there softly less.
fn hole(front: &Pixels) -> Vec<f32> {
    let size = [front.w, front.h];
    let r = (front.w / PAST).max(3);
    let most = |l: &[f32]| l.iter().copied().fold(0.0, f32::max);
    let mean = |l: &[f32]| l.iter().sum::<f32>() / l.len() as f32;
    let own = front.data.chunks_exact(4);
    let own: Vec<f32> = own.map(|c| if c[3] >= SEEN { 1.0 } else { 0.0 }).collect();
    let wide = passed(&own, size, r, true, most);
    let wide = passed(&wide, size, r, false, most);
    let soft = passed(&wide, size, r / 2, true, mean);
    passed(&soft, size, r / 2, false, mean)
}

// What the painter made lighter or darker than it was, known around the hole and led smoothly across it.
struct Drift {
    w: usize,
    h: usize,
    at: Vec<[f32; 3]>,
}

impl Drift {
    fn of(whole: &Pixels, painted: &Pixels, hole: &[f32]) -> Self {
        let w = CELLS.min(whole.w);
        let h = (whole.h * w / whole.w).clamp(1, whole.h);
        let mut sum = vec![([0.0f32; 3], 0.0f32); w * h];
        for (i, much) in hole.iter().enumerate() {
            if *much > 0.0 {
                continue;
            }
            let (x, y) = (i % whole.w, i / whole.w);
            let (a, b) = (whole.at(x, y), painted.at(x, y));
            let cell = &mut sum[y * h / whole.h * w + x * w / whole.w];
            (0..3).for_each(|k| cell.0[k] += a[k] as f32 - b[k] as f32);
            cell.1 += 1.0;
        }
        let known: Vec<bool> = sum.iter().map(|c| c.1 > 0.0).collect();
        let mut at: Vec<[f32; 3]> = sum.iter().map(|(c, n)| c.map(|v| v / n.max(1.0))).collect();
        for _ in 0..ROUNDS {
            for i in (0..w * h).filter(|i| !known[*i]) {
                let (x, y) = (i % w, i / w);
                let beside = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < w).then(|| i + 1),
                    (y > 0).then(|| i - w),
                    (y + 1 < h).then(|| i + w),
                ];
                let n = beside.iter().flatten().count().max(1) as f32;
                at[i] =
                    [0, 1, 2].map(|k| beside.iter().flatten().map(|j| at[*j][k]).sum::<f32>() / n);
            }
        }
        Self { w, h, at }
    }

    fn read(&self, x: f32, y: f32) -> [f32; 3] {
        let place = |v: f32, n: usize| {
            let v = (v * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
            (v as usize, (v as usize + 1).min(n - 1), v.fract())
        };
        let ((x0, x1, u), (y0, y1, v)) = (place(x, self.w), place(y, self.h));
        [0, 1, 2].map(|k| {
            let row = |y: usize| {
                self.at[y * self.w + x0][k] * (1.0 - u) + self.at[y * self.w + x1][k] * u
            };
            row(y0) * (1.0 - v) + row(y1) * v
        })
    }
}

// The place without the thing. INVARIANT: only what the thing covered is taken from the painter. All else is
// the picture itself, so that nothing jumps when the two lie on each other again.
pub fn healed(whole: &Pixels, front: &Pixels, painted: &Pixels) -> Pixels {
    let painted = painted.sized([whole.w, whole.h]);
    let hole = hole(front);
    let drift = Drift::of(whole, &painted, &hole);
    Pixels::new(whole.w, whole.h, |x, y| {
        let own = whole.at(x, y);
        let much = hole[y * whole.w + x];
        if much <= 0.0 {
            return own;
        }
        let off = drift.read(
            (x as f32 + 0.5) / whole.w as f32,
            (y as f32 + 0.5) / whole.h as f32,
        );
        let new = painted.at(x, y);
        let mix = |k: usize| {
            let v = (new[k] as f32 + off[k]).clamp(0.0, 255.0);
            (own[k] as f32 * (1.0 - much) + v * much).round() as u8
        };
        [mix(0), mix(1), mix(2), 255]
    })
}
