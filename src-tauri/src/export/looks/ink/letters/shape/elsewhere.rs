use std::ops::Range;

// Nobody shapes letters here yet: they stand one after the other.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Unit {
    pub level: u8,
    pub breaks: bool,
}

pub struct Cluster {
    pub on: Range<usize>,
    pub glyphs: Vec<(u16, [f32; 2])>,
    pub wide: f32,
}

impl Unit {
    pub fn goes_with(&self, other: &Unit) -> bool {
        self.level == other.level
    }
}

pub fn analyse(_: &[u16], _: bool) -> Option<Vec<Unit>> {
    None
}

pub fn shape(_: usize, _: &[u16], _: &Unit, _: bool) -> Option<Vec<Cluster>> {
    None
}
