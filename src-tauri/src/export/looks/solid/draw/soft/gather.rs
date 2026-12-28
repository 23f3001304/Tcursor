use super::level::Level;
use rayon::prelude::*;

// At how many places around a pixel one looks for what spreads over it: more the further that can be.
const LOOKS: [(f32, usize); 4] = [(2.5, 14), (5.0, 26), (8.0, 40), (f32::MAX, 56)];
const LEVELS: usize = 5;
// The largest spread is looked up in squares of this many pixels.
const CELL: usize = 16;

struct Look {
    way: [f32; 2],
    far: f32,
    // How far it is to the next ones, and the share of the whole round that it stands for.
    gap: f32,
    share: f32,
}

// They lie closer together near the middle, so that small spreads are smooth too.
fn looks(n: usize) -> Vec<Look> {
    let one = |i: usize| {
        let far = (i as f32 + 0.5) / n as f32;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let share = 2.0 * far / n as f32;
        Look {
            way: [c, s],
            far,
            gap: (std::f32::consts::PI * share).sqrt(),
            share,
        }
    };
    (0..n).map(one).collect()
}

// The most that anything near a square of pixels spreads.
fn widest(l: &Level) -> (Vec<f32>, usize) {
    let [w, h] = l.size;
    let (cw, ch) = (w.div_ceil(CELL), h.div_ceil(CELL));
    let mut own = vec![0.0f32; cw * ch];
    for (i, (soft, tone)) in l.soft.iter().zip(&l.tones).enumerate() {
        if tone[3] > 0.0 {
            let c = &mut own[i / w / CELL * cw + i % w / CELL];
            *c = c.max(*soft);
        }
    }
    let most = own.iter().copied().fold(0.0, f32::max);
    let reach = (most / CELL as f32).ceil() as usize;
    let around = |i: usize| {
        let (x, y) = (i % cw, i / cw);
        let rows = y.saturating_sub(reach)..(y + reach + 1).min(ch);
        rows.flat_map(|y| &own[y * cw..][x.saturating_sub(reach)..(x + reach + 1).min(cw)])
            .copied()
            .fold(0.0, f32::max)
    };
    ((0..cw * ch).map(around).collect(), cw)
}

// Spreads every place of a layer over a round as wide as it is soft. With `back` the softer of two things lies
// behind the other and stays there.
pub fn gathered(l: Level, back: bool) -> Level {
    let (widest, wide) = widest(&l);
    let mut levels = vec![l];
    while levels.len() < LEVELS {
        levels.push(levels[levels.len() - 1].half());
    }
    let looks = LOOKS.map(|(most, n)| (most, looks(n)));
    let first = &levels[0];
    let w = first.size[0];
    let one = |i: usize| {
        let (x, y) = (i % w, i / w);
        let most = widest[y / CELL * wide + x / CELL];
        let (own, soft) = (first.tones[i], first.soft[i]);
        if most < 0.6 {
            return own;
        }
        // Its own share: as if the middle of the round lay on it.
        let least = 0.6f32;
        let mut all = 1.0 / soft.max(least).powi(2) * 0.25;
        let mut sum = own.map(|c| c * all);
        let looks = looks.iter().find(|(m, _)| most <= *m);
        for k in looks.iter().flat_map(|(_, all)| all) {
            let (far, gap) = (k.far * most, (k.gap * most).max(1.0));
            let level = gap.log2().clamp(0.0, (LEVELS - 1) as f32) as usize;
            let small = 1.0 / (1 << level) as f32;
            let at = |v: usize, i: usize| (v as f32 + 0.5 + k.way[i] * far) * small - 0.5;
            let (tone, wide) = levels[level].tone(at(x, 0), at(y, 1));
            let wide = if back { wide.min(soft) } else { wide }.max(least);
            let on = ((wide - far) / gap + 0.5).clamp(0.0, 1.0);
            if on > 0.0 {
                let much = on * k.share * most * most / (wide * wide);
                all += much;
                (0..5).for_each(|c| sum[c] += tone[c] * much);
            }
        }
        sum.map(|c| c / all)
    };
    let tones = (0..first.tones.len()).into_par_iter().map(one).collect();
    Level {
        size: first.size,
        tones,
        soft: std::mem::take(&mut levels[0].soft),
    }
}
