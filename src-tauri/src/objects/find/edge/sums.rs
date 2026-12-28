use rayon::prelude::*;

// The mean of a square around every point, `r` points to each side. At the borders it is the mean of what is there.
pub fn mean(src: &[f32], w: usize, r: usize) -> Vec<f32> {
    let h = src.len() / w;
    let mut rows = vec![0.0; src.len()];
    rows.par_chunks_mut(w)
        .zip(src.par_chunks(w))
        .for_each(|(out, row)| {
            let mut sum: f32 = row[..r.min(w)].iter().sum();
            for (x, o) in out.iter_mut().enumerate() {
                if x + r < w {
                    sum += row[x + r];
                }
                if x > r {
                    sum -= row[x - r - 1];
                }
                *o = sum / ((x + r + 1).min(w) - x.saturating_sub(r)) as f32;
            }
        });
    // Bands of rows, so that they can be worked on next to each other.
    let band = h.div_ceil(rayon::current_num_threads()).max(16);
    let mut out = vec![0.0; src.len()];
    out.par_chunks_mut(w * band)
        .enumerate()
        .for_each(|(nth, part)| {
            let first = nth * band;
            let row = |y: usize| &rows[y * w..(y + 1) * w];
            let mut sum = vec![0.0f32; w];
            for y in first.saturating_sub(r + 1)..(first + r).min(h) {
                sum.iter_mut().zip(row(y)).for_each(|(s, v)| *s += v);
            }
            for (i, line) in part.chunks_mut(w).enumerate() {
                let y = first + i;
                if y + r < h {
                    sum.iter_mut().zip(row(y + r)).for_each(|(s, v)| *s += v);
                }
                if y > r {
                    sum.iter_mut()
                        .zip(row(y - r - 1))
                        .for_each(|(s, v)| *s -= v);
                }
                let many = ((y + r + 1).min(h) - y.saturating_sub(r)) as f32;
                line.iter_mut().zip(&sum).for_each(|(o, s)| *o = s / many);
            }
        });
    out
}

type Three = [f32; 3];

// What of `v` the three colours explain, from how all four of them change together.
fn explained(s: [f32; 6], v: Three) -> Three {
    const LEAST: f32 = 1e-4;
    let [rr, rg, rb, gg, gb, bb] = s;
    let (rr, gg, bb) = (rr + LEAST, gg + LEAST, bb + LEAST);
    let (a, b, c) = (gg * bb - gb * gb, rb * gb - rg * bb, rg * gb - rb * gg);
    let (d, e, f) = (rr * bb - rb * rb, rg * rb - rr * gb, rr * gg - rg * rg);
    let all = (rr * a + rg * b + rb * c).max(LEAST * LEAST * LEAST);
    [
        (a * v[0] + b * v[1] + c * v[2]) / all,
        (b * v[0] + d * v[1] + e * v[2]) / all,
        (c * v[0] + e * v[1] + f * v[2]) / all,
    ]
}

// Smooths `v` but keeps an edge wherever the picture `by` has one, also one between two colours that are equally
// bright.
pub fn along(by: &[Vec<f32>; 3], v: &[f32], w: usize, r: usize) -> Vec<f32> {
    let of = |a: &[f32], b: &[f32]| {
        let both: Vec<f32> = a.iter().zip(b).map(|(a, b)| a * b).collect();
        mean(&both, w, r)
    };
    let own = [0, 1, 2].map(|c| mean(&by[c], w, r));
    let mv = mean(v, w, r);
    let with = [0, 1, 2].map(|c| of(&by[c], v));
    const PAIRS: [(usize, usize); 6] = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)];
    let pairs = PAIRS.map(|(a, b)| of(&by[a], &by[b]));
    let line = |i: usize| -> [f32; 4] {
        let s = std::array::from_fn(|k| {
            let (a, b) = PAIRS[k];
            pairs[k][i] - own[a][i] * own[b][i]
        });
        let a = explained(s, [0, 1, 2].map(|c| with[c][i] - own[c][i] * mv[i]));
        let rest = mv[i] - (0..3).map(|c| a[c] * own[c][i]).sum::<f32>();
        [a[0], a[1], a[2], rest]
    };
    let lines: Vec<[f32; 4]> = (0..v.len()).into_par_iter().map(line).collect();
    let calm = [0, 1, 2, 3].map(|c| {
        let one: Vec<f32> = lines.iter().map(|l| l[c]).collect();
        mean(&one, w, r)
    });
    let at = |i: usize| (0..3).map(|c| calm[c][i] * by[c][i]).sum::<f32>() + calm[3][i];
    (0..v.len()).into_par_iter().map(at).collect()
}
