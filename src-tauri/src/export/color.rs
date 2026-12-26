use rayon::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Matrix {
    Bt601,
    #[default]
    Bt709,
    Bt2020,
}

impl Matrix {
    pub fn tag(self) -> &'static str {
        match self {
            Matrix::Bt601 => "smpte170m",
            Matrix::Bt709 => "bt709",
            Matrix::Bt2020 => "bt2020nc",
        }
    }

    pub fn decode(self) -> [f32; 4] {
        match self {
            Matrix::Bt601 => [1.596_027, 0.391_762, 0.812_968, 2.017_232],
            Matrix::Bt709 => [1.792_741, 0.213_249, 0.532_909, 2.112_402],
            Matrix::Bt2020 => [1.678_674, 0.187_326, 0.650_424, 2.141_772],
        }
    }
}

// INVARIANT: untagged video follows its writer. Media Foundation (the recorder) writes BT.709 above
// 576 lines and BT.601 at or below; ffmpeg's own converter writes BT.601 at every size.
pub fn matrix_of(tag: &str, codec: &str, writer: &str, height: u32) -> Matrix {
    match tag {
        "bt709" => Matrix::Bt709,
        "bt470bg" | "smpte170m" | "fcc" => Matrix::Bt601,
        "bt2020nc" | "bt2020c" => Matrix::Bt2020,
        _ if codec == "h264" && !writer.starts_with("Lavc") && height > 576 => Matrix::Bt709,
        _ => Matrix::Bt601,
    }
}

const LUMA_GAIN: f32 = 1.164_384;
const KR: f32 = 0.2126;
const KG: f32 = 0.7152;
const KB: f32 = 0.0722;

#[inline]
pub fn yuv_to_rgb(m: Matrix, y: f32, u: f32, v: f32) -> (u8, u8, u8) {
    let [rv, gu, gv, bu] = m.decode();
    let l = LUMA_GAIN * (y - 16.0);
    let (cb, cr) = (u - 128.0, v - 128.0);
    (
        clamp8(l + rv * cr),
        clamp8(l - gu * cb - gv * cr),
        clamp8(l + bu * cb),
    )
}

#[inline]
fn clamp8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

#[inline]
fn uv_index(w: usize, h: usize, x: usize, y: usize) -> usize {
    w * h + (y / 2) * w + (x / 2) * 2
}

pub fn nv12_to_bgra(nv12: &[u8], w: u32, h: u32, m: Matrix) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut out = vec![0u8; w * h * 4];
    out.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for (x, o) in row.chunks_exact_mut(4).enumerate() {
            let i = uv_index(w, h, x, y);
            let yv = nv12[y * w + x] as f32;
            let (r, g, b) = yuv_to_rgb(m, yv, nv12[i] as f32, nv12[i + 1] as f32);
            o.copy_from_slice(&[b, g, r, 255]);
        }
    });
    out
}

#[inline]
fn luma(p: [f32; 3]) -> f32 {
    16.0 + 219.0 / 255.0 * (KR * p[0] + KG * p[1] + KB * p[2])
}

#[inline]
fn chroma(p: [f32; 3]) -> (f32, f32) {
    let y = KR * p[0] + KG * p[1] + KB * p[2];
    let k = 224.0 / 255.0;
    (
        128.0 + k * (p[2] - y) / (2.0 * (1.0 - KB)),
        128.0 + k * (p[0] - y) / (2.0 * (1.0 - KR)),
    )
}

pub fn bgra_to_nv12(bgra: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut out = vec![0u8; w * h + (w * h) / 2];
    let px = |x: usize, y: usize| {
        let o = (y * w + x) * 4;
        [bgra[o + 2] as f32, bgra[o + 1] as f32, bgra[o] as f32]
    };
    for y in 0..h {
        for x in 0..w {
            out[y * w + x] = clamp8(luma(px(x, y)));
        }
    }
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut sum = [0.0f32; 3];
            for yy in [y, (y + 1).min(h - 1)] {
                for (xx, k) in [
                    (x.saturating_sub(1), 1.0),
                    (x, 2.0),
                    ((x + 1).min(w - 1), 1.0),
                ] {
                    let p = px(xx, yy);
                    for c in 0..3 {
                        sum[c] += p[c] * k / 8.0;
                    }
                }
            }
            let (cb, cr) = chroma(sum);
            let i = uv_index(w, h, x, y);
            out[i] = clamp8(cb);
            out[i + 1] = clamp8(cr);
        }
    }
    out
}

#[cfg(test)]
#[path = "color_tests.rs"]
mod tests;
