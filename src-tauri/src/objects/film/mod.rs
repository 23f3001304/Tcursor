mod read;
mod write;

pub use read::ShapeFilm;
pub use write::Writer;

const MAGIC: &[u8; 8] = b"TCSHAPE1";
const HEAD: usize = 56;
const ENTRY: usize = 24;

// What there is of an object in one picture.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    Nothing,
    // x, y, width and height as shares of the picture.
    Box([f32; 4]),
    // How much of it there is at each point, from 0 to 255, row by row.
    Sheet(Vec<u8>),
}

// The shape of an object over time: a small film with one channel. It only holds the pictures in which the shape
// is another one than before.
//
// The file: a head, then the pictures, then a list of them. All numbers are little endian. The head is the magic
// word, the size (2 x u32), the stretch of the recording that was looked at (2 x u32 ms), the box around
// everything (4 x f32), how many pictures there are (u32), what kind they are (u32) and where the list begins
// (u64). An entry of the list is the moment (u32 ms), how long the data is (u32), where it begins (u64) and the
// part of the picture it holds (4 x u16). A sheet is packed, a box is 4 x f32.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Head {
    pub size: (u32, u32),
    pub from_ms: u32,
    pub to_ms: u32,
    pub around: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    ms: u32,
    len: u32,
    at: u64,
    part: [u16; 4],
}

#[cfg(test)]
#[path = "film_tests.rs"]
mod tests;
