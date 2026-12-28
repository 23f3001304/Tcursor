use crate::ai::director::eyes::Frame;

// Blocks along the longer side, and how many of them make one field of the layout.
const ALONG: u32 = 96;
const FIELD: usize = 6;
// Differences of a channel, of 255: inside a block that holds something, and between two moments of one that moves.
const SEEN: u8 = 20;
const MOVES: f32 = 3.0;

// One moment of the film, coarse: what its blocks hold, and where on the picture something is.
pub struct Moment {
    pub at: u32,
    // How much of the picture holds something, 0 to 1.
    pub filled: f32,
    mean: Vec<[f32; 3]>,
    layout: Vec<f32>,
}

impl Moment {
    pub fn of(at: u32, f: &Frame) -> Self {
        let side = (f.w.max(f.h) / ALONG).max(1) as usize;
        let (w, h) = (f.w as usize, f.h as usize);
        let (across, down) = (w / side, h / side);
        let fields = [across.div_ceil(FIELD), down.div_ceil(FIELD)];
        let mut layout = vec![0.0; fields[0] * fields[1]];
        let mut mean = Vec::with_capacity(across * down);
        let mut held = 0;
        for y in 0..down {
            for x in 0..across {
                let (mut lo, mut hi, mut sum) = ([255u8; 3], [0u8; 3], [0u32; 3]);
                for row in 0..side {
                    let from = ((y * side + row) * w + x * side) * 4;
                    for px in f.px[from..from + side * 4].chunks_exact(4) {
                        for c in 0..3 {
                            lo[c] = lo[c].min(px[c]);
                            hi[c] = hi[c].max(px[c]);
                            sum[c] += px[c] as u32;
                        }
                    }
                }
                mean.push(sum.map(|s| s as f32 / (side * side) as f32));
                if (0..3).any(|c| hi[c] - lo[c] > SEEN) {
                    held += 1;
                    layout[y / FIELD * fields[0] + x / FIELD] += 1.0 / (FIELD * FIELD) as f32;
                }
            }
        }
        Self {
            at,
            filled: held as f32 / (across * down).max(1) as f32,
            mean,
            layout,
        }
    }

    // How much of the picture is another one a moment later, 0 to 1.
    pub fn moved(&self, next: &Moment) -> f32 {
        let other = |(a, b): &(&[f32; 3], &[f32; 3])| (0..3).any(|c| (a[c] - b[c]).abs() > MOVES);
        let n = self.mean.iter().zip(&next.mean).filter(other).count();
        n as f32 / self.mean.len().max(1) as f32
    }

    // How far two pictures have their things at the same places, 0 to 1.
    pub fn like(&self, o: &Moment) -> f32 {
        let both = self.layout.iter().zip(&o.layout);
        let (same, all) = both.fold((0.0, 0.0), |(s, a), (x, y)| (s + x.min(*y), a + x.max(*y)));
        if all > 0.0 {
            same / all
        } else {
            1.0
        }
    }
}
