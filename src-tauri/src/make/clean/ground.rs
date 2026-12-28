use super::Pixels;

type Tone = [f32; 3];

// The colour of a plain ground at every place. Light falls off over a ground, so each colour is a curved
// surface over the picture: 1, x, y, x*x, x*y, y*y, with x and y from -1 to 1.
#[derive(Clone, Debug)]
pub struct Ground([[f32; 6]; 3]);

const EDGE: usize = 40;
const ROUNDS: usize = 4;
// A place of the edge that is further off than this has something standing on it.
const OFF: f32 = 14.0;

fn terms(x: f32, y: f32) -> [f32; 6] {
    [1.0, x, y, x * x, x * y, y * y]
}

// The six numbers that come closest to all points, or `None` when the points do not say enough.
fn solve(mut m: [[f64; 7]; 6]) -> Option<[f32; 6]> {
    for i in 0..6 {
        let p = (i..6).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, p);
        if m[i][i].abs() < 1e-7 {
            return None;
        }
        for r in 0..6 {
            if r != i {
                let k = m[r][i] / m[i][i];
                (i..7).for_each(|c| m[r][c] -= k * m[i][c]);
            }
        }
    }
    Some(std::array::from_fn(|i| (m[i][6] / m[i][i]) as f32))
}

fn middle(mut all: Vec<f32>) -> f32 {
    all.sort_by(f32::total_cmp);
    all[all.len() / 2]
}

impl Ground {
    // From the edge of the picture, where a thing with room around it does not reach. `None` when the edge
    // is not plain.
    pub fn of(p: &Pixels) -> Option<Self> {
        let band = (p.w.min(p.h) / EDGE).max(2);
        let step = (p.w.max(p.h) / 256).max(1);
        let mut points: Vec<([f32; 6], Tone)> = Vec::new();
        for y in (0..p.h).step_by(step) {
            for x in (0..p.w).step_by(step) {
                let near = x.min(p.w - 1 - x).min(y).min(p.h - 1 - y);
                if near < band {
                    let c = p.at(x, y);
                    let [u, v] = place(p, x, y);
                    points.push((terms(u, v), [c[0] as f32, c[1] as f32, c[2] as f32]));
                }
            }
        }
        if points.len() < 24 {
            return None;
        }
        let first: Tone = std::array::from_fn(|k| middle(points.iter().map(|q| q.1[k]).collect()));
        let mut own = Self(first.map(|v| [v, 0.0, 0.0, 0.0, 0.0, 0.0]));
        let mut used = 0;
        for round in 0..ROUNDS {
            let far = if round == 0 { OFF * 3.0 } else { OFF };
            let on: Vec<_> = points
                .iter()
                .filter(|(t, c)| apart(own.tone(t), *c) < far)
                .collect();
            used = on.len();
            let fit = |k: usize| {
                let mut m = [[0f64; 7]; 6];
                for (t, c) in &on {
                    for i in 0..6 {
                        (0..6).for_each(|j| m[i][j] += (t[i] * t[j]) as f64);
                        m[i][6] += (t[i] * c[k]) as f64;
                    }
                }
                solve(m)
            };
            own = Self([fit(0)?, fit(1)?, fit(2)?]);
        }
        (used * 2 > points.len()).then_some(own)
    }

    fn tone(&self, t: &[f32; 6]) -> Tone {
        let sum = |own: [f32; 6]| own.iter().zip(t).map(|(a, b)| a * b).sum::<f32>();
        self.0.map(sum)
    }

    pub fn at(&self, p: &Pixels, x: usize, y: usize) -> Tone {
        let [u, v] = place(p, x, y);
        self.tone(&terms(u, v)).map(|v| v.clamp(0.0, 255.0))
    }
}

fn place(p: &Pixels, x: usize, y: usize) -> [f32; 2] {
    let of = |v: usize, n: usize| v as f32 / (n - 1).max(1) as f32 * 2.0 - 1.0;
    [of(x, p.w), of(y, p.h)]
}

pub fn apart(a: Tone, b: Tone) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max)
}
