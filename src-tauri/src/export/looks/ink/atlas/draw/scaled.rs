use crate::shelf::Image;
use rayon::prelude::*;

type Rgba = [f32; 4];

// Which texels of a line of `n` lie under one of the drawn ones, and how much of each. The line begins at `from` and
// is `long` texels long there. INVARIANT: what lies under one is never less than a whole texel, so an enlarged
// picture is smooth, and at its edge only as much is missing as the edge leaves uncovered.
fn under(at: usize, from: f32, long: f32, n: usize) -> impl Iterator<Item = (usize, f32)> {
    let step = n as f32 / long.max(1e-3);
    let (a, b) = (
        (from + at as f32).max(0.0),
        (from + at as f32 + 1.0).min(long),
    );
    let there = (b - a).max(0.0);
    let mid = (a + b) / 2.0 * step;
    let half = (there * step).max(1.0) / 2.0;
    let (lo, hi) = (mid - half, mid + half);
    let on = if there > 0.0 {
        lo.floor() as i32..hi.ceil() as i32
    } else {
        0..0
    };
    on.map(move |i| {
        let part = (hi.min(i as f32 + 1.0) - lo.max(i as f32)).max(0.0);
        (
            i.clamp(0, n as i32 - 1) as usize,
            part / (2.0 * half) * there,
        )
    })
}

fn added(sum: &mut Rgba, of: Rgba, k: f32) {
    (0..4).for_each(|i| sum[i] += of[i] * k);
}

// A picture that is shown as large as it is, `at` texels from the corner.
fn copied(of: &Image, at: [usize; 2], [w, h]: [usize; 2]) -> Vec<u8> {
    let iw = of.size[0];
    let mut out = vec![0; w * h * 4];
    let n = iw.min(w.saturating_sub(at[0])) * 4;
    let rows = out.chunks_exact_mut(w * 4).skip(at[1]);
    for (line, row) in rows.zip(of.data.chunks_exact(iw * 4)) {
        line[at[0] * 4..][..n].copy_from_slice(&row[..n]);
    }
    out
}

// A picture at another size: `w` times `h` texels, of which it covers `long` from `from` on.
pub fn scaled(of: &Image, from: [f32; 2], long: [f32; 2], [w, h]: [usize; 2]) -> Vec<u8> {
    let [iw, ih] = of.size;
    if iw == 0 || ih == 0 || of.data.len() < iw * ih * 4 {
        return vec![0; w * h * 4];
    }
    let same = |i: usize| (long[i] - of.size[i] as f32).abs() < 0.01;
    if same(0) && same(1) && from.iter().all(|v| *v <= 0.0 && v.fract() == 0.0) {
        return copied(of, from.map(|v| -v as usize), [w, h]);
    }
    let across: Vec<Vec<(usize, f32)>> = (0..w)
        .map(|x| under(x, from[0], long[0], iw).collect())
        .collect();
    let rows: Vec<Vec<Rgba>> = of
        .data
        .par_chunks_exact(iw * 4)
        .take(ih)
        .map(|row| {
            let one = |on: &Vec<(usize, f32)>| {
                let mut sum = [0.0; 4];
                for (i, k) in on {
                    let p = &row[i * 4..i * 4 + 4];
                    added(&mut sum, [p[0], p[1], p[2], p[3]].map(f32::from), *k);
                }
                sum
            };
            across.iter().map(one).collect()
        })
        .collect();
    let mut out = vec![0; w * h * 4];
    out.par_chunks_exact_mut(w * 4)
        .enumerate()
        .for_each(|(y, line)| {
            let mut sums = vec![[0.0; 4]; w];
            for (i, k) in under(y, from[1], long[1], ih) {
                sums.iter_mut()
                    .zip(&rows[i])
                    .for_each(|(s, of)| added(s, *of, k));
            }
            for (p, s) in line.chunks_exact_mut(4).zip(sums) {
                p.copy_from_slice(&s.map(|v| (v + 0.5) as u8));
            }
        });
    out
}

#[cfg(test)]
#[path = "scaled_tests.rs"]
mod tests;
