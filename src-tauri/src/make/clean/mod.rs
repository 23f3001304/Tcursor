mod cut;
mod ground;
mod heal;
mod pixels;
mod seam;

pub use cut::cut;
pub use heal::healed;
pub use pixels::Pixels;
pub use seam::joined;

// Less than this much opacity is not seen.
const SEEN: u8 = 8;
// A thing that was cut out covers at least this much of the picture and at most that much.
const COVERS: [f32; 2] = [0.004, 0.97];

// Whether something was cut out here, and not nothing or everything.
pub fn good(p: &Pixels) -> bool {
    let seen: f32 = p.data.chunks_exact(4).map(|c| c[3] as f32 / 255.0).sum();
    let part = seen / (p.w * p.h).max(1) as f32;
    (COVERS[0]..=COVERS[1]).contains(&part)
}

// Only what is there, with a hair of room, so that it stands on the ground where it is put.
pub fn cropped(p: &Pixels) -> Pixels {
    let [mut lo, mut hi] = [[usize::MAX; 2], [0; 2]];
    for (i, c) in p.data.chunks_exact(4).enumerate() {
        if c[3] >= SEEN {
            for (k, v) in [i % p.w, i / p.w].into_iter().enumerate() {
                (lo[k], hi[k]) = (lo[k].min(v), hi[k].max(v + 1));
            }
        }
    }
    if lo[0] >= hi[0] {
        return p.clone();
    }
    let room = (p.w.max(p.h) / 200).max(2);
    let lo = lo.map(|v| v.saturating_sub(room));
    let hi = [(hi[0] + room).min(p.w), (hi[1] + room).min(p.h)];
    p.part(lo, [hi[0] - lo[0], hi[1] - lo[1]])
}

#[cfg(test)]
#[path = "clean_tests.rs"]
mod tests;
