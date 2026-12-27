use bytemuck::{Pod, Zeroable};

pub const ROWS: usize = 91;

// INVARIANT: the same fields in the same order as `struct U` in `common.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct U(pub [[f32; 4]; ROWS]);

// SAFETY: only floats, without gaps. bytemuck's derive does not know arrays of this length.
unsafe impl Zeroable for U {}
unsafe impl Pod for U {}

pub mod row {
    pub const SIZE: usize = 0;
    pub const KNOB: usize = 1;
    pub const INV: usize = 2;
    pub const BACK: usize = 5;
    pub const FALL: usize = 8;
    pub const WALL: usize = 11;
    pub const LOOK: usize = 12;
    pub const SHADE: usize = 13;
    pub const CUR: usize = 14;
    pub const CUR2: usize = 15;
    pub const HITS: usize = 16;
    pub const RECT: usize = 20;
    pub const RECT2: usize = 21;
    pub const TINT: usize = 22;
    pub const MOVE: usize = 23;
    pub const PTS: usize = 24;
    pub const POSE: usize = 64;
    pub const CARDS: usize = 67;
    pub const LIFTS: usize = 75;
    pub const PICS: usize = 83;
    pub const OPT: usize = 84;
    pub const FLIP: usize = 86;
    pub const TINT2: usize = 87;
    pub const CAM: usize = 88;
    pub const WIN: usize = 89;
    pub const LAYER: usize = 90;
}
