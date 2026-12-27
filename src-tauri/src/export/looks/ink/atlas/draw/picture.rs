use super::field::inside;
use super::outline::one;
use crate::export::looks::ink::letters::fonts::colr::layers;
use crate::export::looks::ink::letters::fonts::made::Part;

// How many points across and down decide the colour of one texel. INVARIANT: each of them lies in a layer or
// beside it, never half: where two layers share an edge, half covered points would let the ground shine through.
const FINE: usize = 4;

fn over(under: &mut [u8; 4], tone: [u8; 4]) {
    let a = tone[3] as u32;
    if a == 255 {
        *under = tone;
        return;
    }
    let part = |v: u32| (v + 127) / 255;
    for (i, u) in under.iter_mut().enumerate() {
        let own = if i < 3 { part(tone[i] as u32 * a) } else { a };
        *u = (own + part(*u as u32 * (255 - a))).min(255) as u8;
    }
}

// An emoji with its colours, `em` texels in an em: RGBA with the opacity in the colours. `from` is its top left
// corner, seen from the start of the baseline.
pub fn picture(parts: &[Part], em: f32, from: [f32; 2], [w, h]: [usize; 2]) -> Vec<u8> {
    let (wide, high) = (w * FINE, h * FINE);
    let from = from.map(|v| v * FINE as f32);
    let mut fine = vec![[0u8; 4]; wide * high];
    for part in parts {
        for layer in layers(part.id) {
            let edges = one(part, layer.id, em * FINE as f32);
            let ends = |i: usize, most: usize| {
                let all = edges.iter().flat_map(|e| [e[0][i], e[1][i]]);
                let (lo, hi) = all.fold((f32::MAX, f32::MIN), |s, v| (s.0.min(v), s.1.max(v)));
                let lo = ((lo - from[i]).floor().max(0.0) as usize).min(most);
                (
                    lo,
                    ((hi - from[i]).ceil().max(0.0) as usize).clamp(lo, most),
                )
            };
            let ((x0, x1), (y0, y1)) = (ends(0, wide), ends(1, high));
            let corner = [from[0] + x0 as f32, from[1] + y0 as f32];
            let ink = inside(&edges, corner, [x1 - x0, y1 - y0]);
            for (i, _) in ink.iter().enumerate().filter(|(_, inn)| **inn) {
                let (row, col) = (i / (x1 - x0), i % (x1 - x0));
                over(&mut fine[(y0 + row) * wide + x0 + col], layer.tone);
            }
        }
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            for row in y * FINE..(y + 1) * FINE {
                for p in &fine[row * wide + x * FINE..row * wide + (x + 1) * FINE] {
                    (0..4).for_each(|i| sum[i] += p[i] as u32);
                }
            }
            let all = (FINE * FINE) as u32;
            out.extend(sum.map(|v| ((v + all / 2) / all) as u8));
        }
    }
    out
}
