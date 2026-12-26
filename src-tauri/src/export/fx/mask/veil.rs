use crate::export::fx::mask::privacy::PrivacyMask;
use crate::export::fx::mask::rrect_sd;
use rayon::prelude::*;

struct Plane<'a> {
    px: &'a mut [u8],
    w: usize,
    h: usize,
    ch: usize,
    scale: f32,
}

type Span = [usize; 4];
type Tap = (usize, usize, f32);

pub fn apply_nv12(buf: &mut [u8], sw: u32, sh: u32, masks: &[PrivacyMask]) {
    let (w, h) = (sw as usize, sh as usize);
    if masks.is_empty() || buf.len() < w * h * 3 / 2 {
        return;
    }
    let (luma, chroma) = buf.split_at_mut(w * h);
    for m in masks {
        let mut planes = [
            Plane {
                px: &mut *luma,
                w,
                h,
                ch: 1,
                scale: 1.0,
            },
            Plane {
                px: &mut *chroma,
                w: w / 2,
                h: h / 2,
                ch: 2,
                scale: 2.0,
            },
        ];
        for p in planes.iter_mut() {
            if m.pixelate {
                pixelate(p, m);
            } else {
                blur(p, m);
            }
        }
    }
}

struct Cover {
    m: PrivacyMask,
    scale: f32,
    inner: [f32; 4],
}

impl Cover {
    fn new(m: &PrivacyMask, scale: f32) -> Cover {
        let e = m.r + 1.0;
        let inner = [m.mn[0] + e, m.mn[1] + e, m.mx[0] - e, m.mx[1] - e];
        Cover {
            m: *m,
            scale,
            inner,
        }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        let (sx, sy) = ((x as f32 + 0.5) * self.scale, (y as f32 + 0.5) * self.scale);
        let i = self.inner;
        if sx > i[0] && sx < i[2] && sy > i[1] && sy < i[3] {
            return 1.0;
        }
        let m = &self.m;
        (1.0 - rrect_sd(sx, sy, m.mn, m.mx, m.r) / m.feather_px.max(1.0)).clamp(0.0, 1.0)
    }
}

fn span(m: &PrivacyMask, p: &Plane) -> Span {
    let pad = m.feather_px.max(1.0) + 1.0;
    let lo = |v: f32, n: usize| (((v - pad) / p.scale).floor().max(0.0) as usize).min(n);
    let hi = |v: f32, n: usize| (((v + pad) / p.scale).ceil().max(0.0) as usize).min(n);
    [
        lo(m.mn[0], p.w),
        lo(m.mn[1], p.h),
        hi(m.mx[0], p.w),
        hi(m.mx[1], p.h),
    ]
}

fn blend(px: &mut u8, v: f32, k: f32) {
    *px = if k >= 1.0 {
        v.round() as u8
    } else {
        (*px as f32 + (v - *px as f32) * k).round() as u8
    };
}

fn tap(off: usize, f: usize, n: usize) -> Tap {
    let v = ((off as f32 + 0.5) / f as f32 - 0.5).clamp(0.0, (n - 1) as f32);
    let i = v as usize;
    (i, (i + 1).min(n - 1), v - i as f32)
}

fn blur(p: &mut Plane, m: &PrivacyMask) {
    let r = (m.amount_px / p.scale).round() as usize;
    let s = span(m, p);
    if r == 0 || s[0] >= s[2] || s[1] >= s[3] {
        return;
    }
    let f = (r / 4).max(1);
    let rd = (r as f32 / f as f32).round().max(1.0) as usize;
    let reach = 3 * r + f;
    let (wx0, wy0) = (s[0].saturating_sub(reach), s[1].saturating_sub(reach));
    let work = [wx0, wy0, (s[2] + reach).min(p.w), (s[3] + reach).min(p.h)];
    let (lw, lh, ch) = (
        (work[2] - wx0).div_ceil(f),
        (work[3] - wy0).div_ceil(f),
        p.ch,
    );
    let mut a = shrink(p, work, f, lw, lh);
    let mut b = vec![0.0f32; a.len()];
    for _ in 0..3 {
        box_pass(&a, &mut b, lw, lh, ch, rd, false);
        box_pass(&b, &mut a, lw, lh, ch, rd, true);
    }
    let cols: Vec<Tap> = (s[0]..s[2]).map(|x| tap(x - wx0, f, lw)).collect();
    let cover = Cover::new(m, p.scale);
    rows(p, s).for_each(|(y, line)| {
        let (y0, y1, ty) = tap(y - wy0, f, lh);
        let (r0, r1) = (y0 * lw * ch, y1 * lw * ch);
        for (i, x) in (s[0]..s[2]).enumerate() {
            let k = cover.at(x, y);
            if k <= 0.0 {
                continue;
            }
            let (c0, c1, tx) = (cols[i].0 * ch, cols[i].1 * ch, cols[i].2);
            let q = x * ch;
            for c in 0..ch {
                let top = a[r0 + c0 + c] + (a[r0 + c1 + c] - a[r0 + c0 + c]) * tx;
                let bottom = a[r1 + c0 + c] + (a[r1 + c1 + c] - a[r1 + c0 + c]) * tx;
                blend(&mut line[q + c], top + (bottom - top) * ty, k);
            }
        }
    });
}

fn rows<'a>(
    p: &'a mut Plane,
    s: Span,
) -> impl IndexedParallelIterator<Item = (usize, &'a mut [u8])> {
    let row = p.w * p.ch;
    p.px[s[1] * row..s[3] * row]
        .par_chunks_mut(row)
        .enumerate()
        .map(move |(i, line)| (s[1] + i, line))
}

fn shrink(p: &Plane, [x0, y0, x1, y1]: Span, f: usize, lw: usize, lh: usize) -> Vec<f32> {
    let ch = p.ch;
    let mut a = vec![0.0f32; lw * lh * ch];
    let small = a.par_chunks_mut(lw * ch).enumerate();
    small.for_each(|(ly, row)| {
        let top = y0 + ly * f;
        let hh = f.min(y1 - top);
        for y in top..top + hh {
            let src = &p.px[(y * p.w + x0) * ch..(y * p.w + x1) * ch];
            for (out, cell) in row.chunks_exact_mut(ch).zip(src.chunks(f * ch)) {
                for px in cell.chunks_exact(ch) {
                    for c in 0..ch {
                        out[c] += px[c] as f32;
                    }
                }
            }
        }
        for (lx, out) in row.chunks_exact_mut(ch).enumerate() {
            let n = (f.min(x1 - x0 - lx * f) * hh) as f32;
            out.iter_mut().for_each(|v| *v /= n);
        }
    });
    a
}

fn box_pass(src: &[f32], dst: &mut [f32], w: usize, h: usize, ch: usize, r: usize, vertical: bool) {
    let (lines, len, line_step, item) = if vertical {
        (w, h, ch, w * ch)
    } else {
        (h, w, w * ch, ch)
    };
    for l in 0..lines {
        for c in 0..ch {
            let at = |i: usize| l * line_step + i * item + c;
            let (mut sum, mut cnt) = (0.0f32, 0.0f32);
            for i in 0..(r + 1).min(len) {
                sum += src[at(i)];
                cnt += 1.0;
            }
            for i in 0..len {
                dst[at(i)] = sum / cnt;
                if i + r + 1 < len {
                    sum += src[at(i + r + 1)];
                    cnt += 1.0;
                }
                if i >= r {
                    sum -= src[at(i - r)];
                    cnt -= 1.0;
                }
            }
        }
    }
}

fn pixelate(p: &mut Plane, m: &PrivacyMask) {
    let cell = (m.amount_px / p.scale).max(1.0);
    let s = span(m, p);
    if s[0] >= s[2] || s[1] >= s[3] {
        return;
    }
    let (ax, ay, ch) = (m.mn[0] / p.scale, m.mn[1] / p.scale, p.ch);
    let idx = |v: usize, a: f32| ((v as f32 + 0.5 - a) / cell).floor() as i64;
    let edge =
        |i: i64, a: f32, n: usize| ((a + i as f32 * cell - 0.5).ceil().max(0.0) as usize).min(n);
    let (i0, j0) = (idx(s[0], ax), idx(s[1], ay));
    let (ni, nj) = (
        (idx(s[2] - 1, ax) - i0 + 1) as usize,
        (idx(s[3] - 1, ay) - j0 + 1) as usize,
    );
    let (xs, xe) = (
        edge(i0, ax, p.w).min(s[0]),
        edge(i0 + ni as i64, ax, p.w).max(s[2]),
    );
    let (ys, ye) = (
        edge(j0, ay, p.h).min(s[1]),
        edge(j0 + nj as i64, ay, p.h).max(s[3]),
    );
    let cols: Vec<i64> = (xs..xe).map(|x| idx(x, ax) - i0).collect();
    let mut avg = vec![0.0f32; ni * nj * ch];
    avg.par_chunks_mut(ni * ch)
        .enumerate()
        .for_each(|(j, out)| {
            let mut n = vec![0.0f32; ni];
            for y in (ys..ye).filter(|&y| idx(y, ay) - j0 == j as i64) {
                let row = &p.px[(y * p.w + xs) * ch..(y * p.w + xe) * ch];
                for (px, &i) in row.chunks_exact(ch).zip(&cols) {
                    if (0..ni as i64).contains(&i) {
                        let at = i as usize;
                        n[at] += 1.0;
                        for c in 0..ch {
                            out[at * ch + c] += px[c] as f32;
                        }
                    }
                }
            }
            for (cell, n) in out.chunks_exact_mut(ch).zip(&n) {
                cell.iter_mut().for_each(|v| *v /= n.max(1.0));
            }
        });
    let cover = Cover::new(m, p.scale);
    rows(p, s).for_each(|(y, line)| {
        let row = (idx(y, ay) - j0) as usize * ni;
        for x in s[0]..s[2] {
            let k = cover.at(x, y);
            if k > 0.0 {
                let (at, q) = ((row + cols[x - xs] as usize) * ch, x * ch);
                for c in 0..ch {
                    blend(&mut line[q + c], avg[at + c], k);
                }
            }
        }
    });
}

#[cfg(test)]
#[path = "veil_tests.rs"]
mod tests;
