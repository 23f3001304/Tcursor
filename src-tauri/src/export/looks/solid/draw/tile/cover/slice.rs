use super::super::super::view::Face;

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
