use super::super::super::view::Face;
use super::{Cover, Mask, NONE, SPOTS};

// Only what lies between these depths is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    pub from: f32,
    pub to: f32,
}

impl Default for Slice {
    fn default() -> Self {
        Slice {
            from: f32::NEG_INFINITY,
            to: f32::INFINITY,
        }
    }
}

impl Slice {
    // INVARIANT: all spots of a face in one pixel lie in the same slice, or the two slices that meet there would
    // both fill only a part of it.
    pub fn has(&self, f: &Face, middle: f32) -> bool {
        let deep = middle.max(f.depths[0]).min(f.depths[1]);
        self.from < deep && deep <= self.to
    }

    // Whether anything between two depths may lie in it.
    pub fn meets(&self, [lo, hi]: [f32; 2]) -> bool {
        hi > self.from && lo <= self.to
    }
}

// What a slice shows in a pixel.
impl Cover {
    // How deep the solid things are that are seen in a pixel with more than one, on the average.
    pub fn mean(&self, pixel: usize) -> Option<f32> {
        let (ids, near) = &self.spots[pixel];
        let seen = ids.iter().zip(near).filter(|(id, _)| **id != NONE);
        let (sum, n) = seen.fold((0.0, 0), |(sum, n), (_, z)| (sum + z, n + 1));
        (n > 0).then(|| sum / n as f32)
    }

    // The spots of a pixel at which anything is seen.
    pub fn filled(&self, pixel: usize) -> Mask {
        let ids = self.ids(pixel);
        let solid = (0..SPOTS).filter(|s| ids[*s] != NONE);
        let clear = self.through(pixel).iter().map(|l| l.mask);
        clear.chain(solid.map(|s| 1 << s)).fold(0, |a, b| a | b)
    }
}
