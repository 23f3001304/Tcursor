use rayon::prelude::*;

// A colour that is linear and holds its opacity already, that opacity, and the one of the whole scene there.
pub type Tone = [f32; 5];

// One size of a layer: its colours, and how soft it is there.
#[derive(Clone, Default)]
pub struct Level {
    pub size: [usize; 2],
    pub tones: Vec<Tone>,
    pub soft: Vec<f32>,
}

impl Level {
    // Between the four nearest places, where whole numbers lie in the middle of a place.
    fn four(&self, x: f32, y: f32) -> [(usize, f32); 4] {
        let [w, h] = self.size;
        let find = |v: f32, n: usize| {
            let v = v.clamp(0.0, (n - 1) as f32);
            (v as usize, (v as usize + 1).min(n - 1), v.fract())
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (find(x, w), find(y, h));
        [
            (y0 * w + x0, (1.0 - fx) * (1.0 - fy)),
            (y0 * w + x1, fx * (1.0 - fy)),
            (y1 * w + x0, (1.0 - fx) * fy),
            (y1 * w + x1, fx * fy),
        ]
    }

    pub fn tone(&self, x: f32, y: f32) -> (Tone, f32) {
        let (mut c, mut soft) = ([0.0f32; 5], 0.0);
        for (i, k) in self.four(x, y) {
            let t = &self.tones[i];
            (0..5).for_each(|n| c[n] += t[n] * k);
            soft += self.soft[i] * k;
        }
        (c, soft)
    }

    // Half as large, each place the middle of four.
    pub fn half(&self) -> Level {
        let [w, h] = self.size;
        let size = [w.div_ceil(2), h.div_ceil(2)];
        let four = |i: usize| {
            let (x, y) = (i % size[0] * 2, i / size[0] * 2);
            let (x1, y1) = ((x + 1).min(w - 1), (y + 1).min(h - 1));
            [y * w + x, y * w + x1, y1 * w + x, y1 * w + x1]
        };
        let one = |i: usize| {
            let all = four(i);
            let tone = |c: usize| all.iter().map(|i| self.tones[*i][c]).sum::<f32>() * 0.25;
            let soft = all.iter().map(|i| self.soft[*i]).sum::<f32>() * 0.25;
            (std::array::from_fn(tone), soft)
        };
        let all = 0..size[0] * size[1];
        let (tones, soft) = all.into_par_iter().map(one).unzip();
        Level { size, tones, soft }
    }

    // `seen` is how much of each place shows something whose softness is known. Elsewhere a layer is as soft as what
    // lies around that place.
    pub fn filled(&mut self, seen: Vec<f32>) {
        let sums: Vec<f32> = self.soft.iter().zip(&seen).map(|(s, k)| s * k).collect();
        let (soft, _) = known(sums, seen, self.size);
        self.soft = soft;
    }
}

// The mean of what is known at each place, and what lies around it where nothing is. `sums` are already
// multiplied by `seen`.
fn known(mut sums: Vec<f32>, mut seen: Vec<f32>, [w, h]: [usize; 2]) -> (Vec<f32>, Vec<f32>) {
    let size = [w.div_ceil(2), h.div_ceil(2)];
    if w * h > 1 && seen.iter().any(|v| *v < 0.5) {
        let small = |from: &[f32]| -> Vec<f32> {
            let one = |i: usize| {
                let (x, y) = (i % size[0] * 2, i / size[0] * 2);
                let (x1, y1) = ((x + 1).min(w - 1), (y + 1).min(h - 1));
                (from[y * w + x] + from[y * w + x1] + from[y1 * w + x] + from[y1 * w + x1]) * 0.25
            };
            (0..size[0] * size[1]).into_par_iter().map(one).collect()
        };
        let (soft, there) = known(small(&sums), small(&seen), size);
        let around = Level {
            size,
            tones: vec![],
            soft,
        };
        let all = sums.par_iter_mut().zip(&mut seen).enumerate();
        all.for_each(|(i, (sum, k))| {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            if *k < 1.0 {
                let four = around.four(x / 2.0 - 0.25, y / 2.0 - 0.25);
                let own: f32 = four.iter().map(|(i, s)| around.soft[*i] * s).sum();
                let has: f32 = four.iter().map(|(i, s)| there[*i] * s).sum();
                let more = 1.0 - *k;
                (*sum, *k) = (*sum + own * more, *k + has.min(1.0) * more);
            }
        });
    }
    let soft = sums
        .iter()
        .zip(&seen)
        .map(|(s, k)| if *k > 1e-4 { s / k } else { 0.0 })
        .collect();
    let there = seen.iter().map(|k| (k * 1e4).min(1.0)).collect();
    (soft, there)
}
