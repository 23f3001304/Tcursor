use super::ground::{apart, Ground};
use super::Pixels;
use std::collections::HashSet;

type Tone = [f32; 3];

// So close to the ground a pixel is ground, and from so far on it is surely not.
const SAME: f32 = 9.0;
const SURE: f32 = 26.0;
// A closed place inside a thing is a hole when it is as good as the ground itself and turns into the thing
// within so many pixels, nearly all around. A shine does not.
const HOLE: f32 = 5.0;
const RIM: usize = 2;
const AROUND: f32 = 0.8;
// Smaller than one of so many pixels is dust.
const DUST: usize = 4000;
// How far an edge is soft, in pixels.
const SOFT: usize = 3;
// A shadow is the ground itself, only darker, without an edge, and darker towards the thing.
const DARKEST: f32 = 0.3;
const SHADOW_TINT: f32 = 0.035;
const NOISE: f32 = 3.0;
// How much it changes from pixel to pixel: first gently, and close to the thing, in a band of one of so many
// parts of the picture, steeply. A shiny grey thing looks the same, so the band has to be thin.
const GENTLE: f32 = 4.0;
const STEEP: f32 = 10.0;
const BAND: usize = 80;

struct Work<'a> {
    p: &'a Pixels,
    ground: Vec<Tone>,
    far: Vec<f32>,
}

fn tone(p: &Pixels, i: usize) -> Tone {
    [0, 1, 2].map(|k| p.data[i * 4 + k] as f32)
}

impl Work<'_> {
    fn beside(&self, i: usize) -> impl Iterator<Item = usize> {
        let (w, h) = (self.p.w, self.p.h);
        let (x, y) = (i % w, i / w);
        let all = [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ];
        all.into_iter().flatten()
    }

    // Whether the ground goes on from one pixel to the next.
    fn on(&self, i: usize, from: usize, step: f32) -> bool {
        let (c, before, g) = (tone(self.p, i), tone(self.p, from), self.ground[i]);
        let lit = self.far[i] < SAME;
        if lit && self.far[from] < SAME {
            return true;
        }
        let brighter = [0, 1, 2].iter().any(|k| c[*k] > before[*k] + NOISE);
        if brighter || apart(c, before) > step {
            return false;
        }
        let part = [0, 1, 2].map(|k| c[k] / g[k].max(1.0));
        let [lo, hi] = [f32::min, f32::max].map(|f| part.into_iter().reduce(f).unwrap_or(1.0));
        lit || (lo >= DARKEST && hi <= 1.02 && hi - lo <= SHADOW_TINT)
    }

    // Goes on from `line` over the ground, at most so many pixels.
    fn flood(&self, mut line: Vec<usize>, bare: &mut [bool], step: f32, most: usize) {
        for _ in 0..most {
            let mut next = Vec::new();
            for i in line {
                for j in self.beside(i) {
                    if !bare[j] && self.on(j, i, step) {
                        bare[j] = true;
                        next.push(j);
                    }
                }
            }
            if next.is_empty() {
                return;
            }
            line = next;
        }
    }

    fn hole(&self, one: &[usize]) -> bool {
        let mean = one.iter().map(|i| self.far[*i]).sum::<f32>() / one.len() as f32;
        let within = |i: &usize| self.beside(*i).all(|j| self.far[j] < SAME);
        if mean >= HOLE || !one.iter().any(within) {
            return false;
        }
        let mut seen: HashSet<usize> = one.iter().copied().collect();
        let mut rim = one.to_vec();
        (0..RIM).any(|_| {
            let next = rim.iter().flat_map(|i| self.beside(*i));
            rim = next.filter(|j| seen.insert(*j)).collect();
            let thing = rim.iter().filter(|i| self.far[**i] >= SURE).count();
            thing > 0 && thing as f32 >= rim.len() as f32 * AROUND
        })
    }

    // Where the ground can be seen: from the edge inwards, and through holes.
    fn bare(&self) -> Vec<bool> {
        let (w, h) = (self.p.w, self.p.h);
        let mut bare = vec![false; w * h];
        let edge = (0..w * h).filter(|i| {
            let (x, y) = (i % w, i / w);
            (x == 0 || y == 0 || x + 1 == w || y + 1 == h) && self.on(*i, *i, 0.0)
        });
        let edge: Vec<usize> = edge.collect();
        edge.iter().for_each(|i| bare[*i] = true);
        self.flood(edge, &mut bare, GENTLE, usize::MAX);
        let rest = (0..w * h).filter(|i| bare[*i]).collect();
        self.flood(rest, &mut bare, STEEP, w.max(h) / BAND);
        let mut looked = bare.clone();
        for i in 0..w * h {
            if looked[i] || self.far[i] >= SAME {
                continue;
            }
            let (mut one, mut at) = (vec![i], 0);
            looked[i] = true;
            while at < one.len() {
                for j in self.beside(one[at]) {
                    if self.far[j] < SAME && !std::mem::replace(&mut looked[j], true) {
                        one.push(j);
                    }
                }
                at += 1;
            }
            if self.hole(&one) {
                one.iter().for_each(|i| bare[*i] = true);
            }
        }
        bare
    }

    // How many steps each pixel is away from the ones that are `true`, up to `most`.
    fn steps(&self, from: &[bool], most: usize) -> Vec<usize> {
        let mut out: Vec<usize> = from
            .iter()
            .map(|b| if *b { 0 } else { usize::MAX })
            .collect();
        let mut line: Vec<usize> = (0..out.len()).filter(|i| from[*i]).collect();
        for n in 1..=most {
            let mut next = Vec::new();
            for i in line {
                for j in self.beside(i) {
                    if out[j] == usize::MAX {
                        out[j] = n;
                        next.push(j);
                    }
                }
            }
            line = next;
        }
        out
    }

    // The colours of the thing and of the ground next to a soft pixel, from pixels that are only one of them.
    // The ground can lie in a shadow there.
    fn sides(&self, i: usize, steps: &[usize]) -> [Option<Tone>; 2] {
        let (w, h) = (self.p.w as isize, self.p.h as isize);
        let (x, y) = (i as isize % w, i as isize / w);
        let far = SOFT as isize + 2;
        let (mut sum, mut n) = ([[0.0; 3]; 2], [0.0; 2]);
        let mut thin = i;
        for dy in -far..=far {
            for dx in -far..=far {
                let (px, py) = (x + dx, y + dy);
                if px < 0 || py < 0 || px >= w || py >= h {
                    continue;
                }
                let j = (py * w + px) as usize;
                if dx.abs() <= 1 && dy.abs() <= 1 && self.far[j] > self.far[thin] {
                    thin = j;
                }
                let side = match steps[j] {
                    0 => 1,
                    n if n > SOFT && self.far[j] >= SAME => 0,
                    _ => continue,
                };
                let much = 1.0 / (1 + dx * dx + dy * dy) as f32;
                let c = tone(self.p, j);
                (0..3).for_each(|k| sum[side][k] += c[k] * much);
                n[side] += much;
            }
        }
        let mean = |s: usize| (n[s] > 0.0).then(|| sum[s].map(|v| v / n[s]));
        // Hair is soft through and through. There it is the pixel beside it that has the least ground in it.
        let hair = self.far[thin] >= SURE;
        [mean(0).or(hair.then(|| tone(self.p, thin))), mean(1)]
    }

    // INVARIANT: a soft pixel is the thing over the ground. Its opacity is how far it lies between the two
    // colours, and it gets the colour of the thing alone, so no light rim of the ground stays on it.
    fn soft(&self, i: usize, steps: &[usize]) -> [u8; 4] {
        let [own, ground] = self.sides(i, steps);
        let (c, g) = (tone(self.p, i), ground.unwrap_or(self.ground[i]));
        let whole = |a: f32, own: Tone| {
            let [r, g, b] = own.map(|v| v.round().clamp(0.0, 255.0) as u8);
            [r, g, b, (a * 255.0).round() as u8]
        };
        let alone = |a: f32| -> Tone { [0, 1, 2].map(|k| g[k] + (c[k] - g[k]) / a.max(0.05)) };
        let Some(own) = own else {
            let a = ((apart(c, g) - SAME * 0.5) / SURE).clamp(0.0, 1.0);
            return whole(a, alone(a));
        };
        let (mut up, mut down) = (0.0, 0.0);
        for k in 0..3 {
            up += (c[k] - g[k]) * (own[k] - g[k]);
            down += (own[k] - g[k]).powi(2);
        }
        let a = (up / down.max(1.0)).clamp(0.0, 1.0);
        // With much ground in it the pixel itself says too little about its own colour.
        let sure = ((a - 0.4) / 0.4).clamp(0.0, 1.0);
        let alone = alone(a);
        whole(a, [0, 1, 2].map(|k| own[k] + (alone[k] - own[k]) * sure))
    }
}

// Cuts a thing out that stands alone on a plain ground. `None` when the ground is not plain.
pub fn cut(p: &Pixels) -> Option<Pixels> {
    let ground = Ground::of(p)?;
    let ground: Vec<Tone> = (0..p.w * p.h)
        .map(|i| ground.at(p, i % p.w, i / p.w))
        .collect();
    let far = ground.iter().enumerate();
    let far = far.map(|(i, g)| apart(tone(p, i), *g)).collect();
    let work = Work { p, ground, far };
    let bare = work.bare();
    let steps = work.steps(&bare, SOFT + 1);
    let mut out = p.clone();
    for (i, c) in out.data.chunks_exact_mut(4).enumerate() {
        match steps[i] {
            0 => c.copy_from_slice(&[0; 4]),
            n if n <= SOFT => c.copy_from_slice(&work.soft(i, &steps)),
            _ => {}
        }
    }
    dusted(&work, &mut out);
    Some(out)
}

// Takes away crumbs that belong to nothing.
fn dusted(work: &Work, out: &mut Pixels) {
    let n = out.w * out.h;
    let mut looked: Vec<bool> = (0..n).map(|i| out.data[i * 4 + 3] == 0).collect();
    for i in 0..n {
        if looked[i] {
            continue;
        }
        let (mut one, mut at) = (vec![i], 0);
        looked[i] = true;
        while at < one.len() {
            for j in work.beside(one[at]) {
                if !std::mem::replace(&mut looked[j], true) {
                    one.push(j);
                }
            }
            at += 1;
        }
        if one.len() < n / DUST {
            one.iter().for_each(|i| out.data[i * 4 + 3] = 0);
        }
    }
}
