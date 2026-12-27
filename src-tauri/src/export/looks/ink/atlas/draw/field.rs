use super::outline::{shell, Edge};

// A picture of distances: 128 lies on the edge of the letter, more is inside.
pub struct Field {
    pub size: [usize; 2],
    pub data: Vec<u8>,
}

fn away([a, b]: &Edge, x: f32, y: f32) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (px, py) = (x - a[0], y - a[1]);
    let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (ex, ey) = (px - dx * t, py - dy * t);
    ex * ex + ey * ey
}

// Which texels lie in the ink, line by line.
pub fn inside(edges: &[Edge], [x0, y0]: [f32; 2], [w, h]: [usize; 2]) -> Vec<bool> {
    let mut out = vec![false; w * h];
    let mut hits: Vec<Vec<(f32, i32)>> = vec![Vec::new(); h];
    for [a, b] in edges {
        let (lo, hi, way) = if a[1] < b[1] { (a, b, 1) } else { (b, a, -1) };
        let from = (lo[1] - y0 - 0.5).ceil().max(0.0) as usize;
        let to = ((hi[1] - y0 - 0.5).ceil().max(0.0) as usize).min(h);
        for (row, hits) in hits.iter_mut().enumerate().take(to).skip(from) {
            let y = y0 + row as f32 + 0.5;
            let t = (y - lo[1]) / (hi[1] - lo[1]);
            hits.push((lo[0] + (hi[0] - lo[0]) * t, way));
        }
    }
    for (row, hits) in hits.iter_mut().enumerate() {
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut turns = 0;
        for (i, &(x, way)) in hits.iter().enumerate() {
            turns += way;
            let Some(next) = hits.get(i + 1).filter(|_| turns != 0) else {
                continue;
            };
            let from = ((x - x0 - 0.5).ceil().max(0.0) as usize).min(w);
            let to = ((next.0 - x0 - 0.5).ceil().max(0.0) as usize).clamp(from, w);
            out[row * w + from..row * w + to].fill(true);
        }
    }
    out
}

// Distances up to `reach` texels from the edge of an outline. `from` is the picture's top left corner, seen
// from the start of the baseline.
pub fn field(all: &[Edge], from: [f32; 2], size: [usize; 2], reach: f32) -> Field {
    let [w, h] = size;
    let ink = inside(all, from, size);
    let mut near = vec![reach * reach; w * h];
    for e in shell(all) {
        let span = |i: usize, most: usize| {
            let (lo, hi) = (e[0][i].min(e[1][i]), e[0][i].max(e[1][i]));
            let a = (lo - from[i] - reach - 0.5).floor().max(0.0) as usize;
            let b = (hi - from[i] + reach + 0.5).ceil().max(0.0) as usize;
            a.min(most)..b.min(most)
        };
        for row in span(1, h) {
            let y = from[1] + row as f32 + 0.5;
            for col in span(0, w) {
                let d = away(&e, from[0] + col as f32 + 0.5, y);
                let n = &mut near[row * w + col];
                if d < *n {
                    *n = d;
                }
            }
        }
    }
    let byte = |(d, inn): (&f32, &bool)| {
        let d = d.sqrt() * if *inn { 1.0 } else { -1.0 };
        ((0.5 + d / (2.0 * reach)) * 255.0).round() as u8
    };
    Field {
        size,
        data: near.iter().zip(&ink).map(byte).collect(),
    }
}
