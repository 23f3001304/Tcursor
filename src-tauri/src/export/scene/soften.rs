use rayon::prelude::*;

const PASSES: usize = 3;

// A fixed pattern of thresholds, one per pixel. Rounding a slow ramp against it instead of against a
// half turns the steps of an eight-bit gradient into fine grain.
pub fn grain(x: usize, y: usize) -> f32 {
    let v = (0.067_110_56 * x as f32 + 0.005_837_15 * y as f32).fract();
    (52.982_918 * v).fract()
}

// The radius that makes `PASSES` boxes in a row spread as far as one box of radius `r`.
fn pass_radius(r: usize) -> usize {
    let wide = (2 * r + 1).pow(2) as f32 - 1.0;
    (((wide / PASSES as f32 + 1.0).sqrt() - 1.0) / 2.0).round() as usize
}

fn slide(from: &[[u32; 4]], to: &mut [[u32; 4]], r: usize) {
    let (last, n) = (from.len() - 1, (2 * r + 1) as u32);
    let mut sum = [0u32; 4];
    for i in 0..=2 * r {
        let p = from[i.saturating_sub(r).min(last)];
        (0..4).for_each(|c| sum[c] += p[c]);
    }
    for (i, out) in to.iter_mut().enumerate() {
        *out = sum.map(|v| (v + n / 2) / n);
        let (add, gone) = (from[(i + r + 1).min(last)], from[i.saturating_sub(r)]);
        (0..4).for_each(|c| sum[c] = sum[c] + add[c] - gone[c]);
    }
}

fn soften_line(line: &mut Vec<[u32; 4]>, spare: &mut Vec<[u32; 4]>, r: usize) {
    spare.resize(line.len(), [0; 4]);
    for _ in 0..PASSES {
        slide(line, spare, r);
        std::mem::swap(line, spare);
    }
}

fn turned<T: Copy + Default + Send + Sync>(px: &[T], w: usize) -> Vec<T> {
    let h = px.len() / w;
    let mut out = vec![T::default(); px.len()];
    out.par_chunks_mut(h * 16)
        .enumerate()
        .for_each(|(k, cols)| {
            for y in 0..h {
                for (i, col) in cols.chunks_exact_mut(h).enumerate() {
                    col[y] = px[y * w + k * 16 + i];
                }
            }
        });
    out
}

fn soften_lines(px: &mut [[u16; 4]], w: usize, r: usize) {
    px.par_chunks_mut(w).for_each_init(
        || (Vec::new(), Vec::new()),
        |(line, spare), row| {
            line.clear();
            line.extend(row.iter().map(|p| p.map(u32::from)));
            soften_line(line, spare, r);
            for (p, v) in row.iter_mut().zip(line.iter()) {
                *p = v.map(|c| c as u16);
            }
        },
    );
}

pub fn soften(buf: &mut [u8], w: usize, r: usize) {
    if r == 0 || w == 0 || buf.is_empty() {
        return;
    }
    let r = pass_radius(r).max(1);
    let mut px: Vec<[u16; 4]> = buf
        .par_chunks_exact(4)
        .map(|p| [p[0], p[1], p[2], p[3]].map(|c| (c as u16) << 8))
        .collect();
    let h = px.len() / w;
    soften_lines(&mut px, w, r);
    let mut px = turned(&px, w);
    soften_lines(&mut px, h, r);
    let px = turned(&px, h);
    buf.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for (x, (out, p)) in row.chunks_exact_mut(4).zip(&px[y * w..]).enumerate() {
            let lift = (grain(x, y) * 256.0) as u16;
            (0..4).for_each(|c| out[c] = (p[c].saturating_add(lift) >> 8) as u8);
        }
    });
}

#[cfg(test)]
#[path = "soften_tests.rs"]
mod tests;
