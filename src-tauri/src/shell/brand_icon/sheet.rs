use crate::export::pipeline::pngio;
use fast_image_resize as fr;
use std::ops::Range;

// Drawn by `tools/brand/build.mjs --alive`, which has the same numbers.
const ALIVE: &[u8] = include_bytes!("../../../icons/alive.png");
const ICON_REC: &[u8] = include_bytes!("../../../icons/icon-rec.png");
pub const SIZE: u32 = 64;
const COLUMNS: usize = 16;
pub const FPS: u32 = 12;
pub const OPENING: Range<usize> = 0..52;
pub const WAVES: Range<usize> = 52..124;
pub const HOP: Range<usize> = 124..144;

// The pictures of the moving icon, cut out one by one.
pub struct Sheet(Vec<u8>);

impl Sheet {
    pub fn open() -> Option<Self> {
        let (px, w, h) = pngio::rgba(ALIVE)?;
        let rows = HOP.end.div_ceil(COLUMNS) as u32;
        ((w, h) == (SIZE * COLUMNS as u32, SIZE * rows)).then_some(Self(px))
    }

    pub fn picture(&self, n: usize) -> Vec<u8> {
        let side = SIZE as usize * 4;
        let row = side * COLUMNS;
        let first = (n / COLUMNS) * SIZE as usize * row + (n % COLUMNS) * side;
        let lines = (0..SIZE as usize).map(|y| first + y * row);
        lines
            .flat_map(|at| self.0[at..at + side].to_vec())
            .collect()
    }
}

pub fn recording() -> Option<(Vec<u8>, u32)> {
    let (px, w, h) = pngio::rgba(ICON_REC)?;
    (w == h).then_some((px, w))
}

pub fn scaled(px: Vec<u8>, from: u32, to: u32) -> Option<Vec<u8>> {
    if from == to {
        return Some(px);
    }
    let whole = fr::images::Image::from_vec_u8(from, from, px, fr::PixelType::U8x4).ok()?;
    let mut small = fr::images::Image::new(to, to, fr::PixelType::U8x4);
    fr::Resizer::new().resize(&whole, &mut small, None).ok()?;
    Some(small.into_vec())
}
