use super::cut::Cut;
use super::Glyph;
use crate::shelf::Image;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// In place of a font's number: a whole picture, handled like an emoji.
pub const PICTURED: u8 = 252;

// How many ems the longer side of a picture is. At the finest grain it then just fits into the atlas.
pub const LONG: f32 = 4.5;

// The longest side of a picture that lies in the atlas as it is, and how many of its pixels an em has there.
pub const SHARP: f32 = 2040.0;
const FINEST: f32 = 448.0;

#[derive(Default)]
struct Kept {
    new: HashMap<u32, Arc<Image>>,
    old: HashMap<u32, Arc<Image>>,
    bytes: usize,
}

// As many as can be seen within a few frames, or as much of them as one frame can hold.
const HALF: usize = 48;
const HALF_BYTES: usize = 192 << 20;
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

pub fn number(name: &str) -> u32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in name.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h ^ (h >> 32)) as u32
}

// A picture as a letter with its top left corner at the start of the baseline. INVARIANT: `name` stands for what
// can be seen in it, because the numbers of the atlases follow from it.
pub fn pictured(name: &str, image: Arc<Image>) -> Glyph {
    let [w, h] = image.size.map(|v| v.max(1) as f32);
    stored(name, image, LONG / w.max(h))
}

// The same for one that was made at the size at which it is shown: every pixel stays the one it is.
pub fn sharp(name: &str, image: Arc<Image>) -> Glyph {
    match image.size.iter().any(|v| *v as f32 > SHARP) {
        true => pictured(name, image),
        false => stored(name, image, 1.0 / FINEST),
    }
}

fn stored(name: &str, image: Arc<Image>, k: f32) -> Glyph {
    let id = number(name);
    let [w, h] = image.size.map(|v| v.max(1) as f32);
    let mut lock = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = lock.get_or_insert_default();
    let bytes = image.data.len();
    if kept.new.insert(id, image).is_none() {
        kept.bytes += bytes;
    }
    if kept.new.len() > HALF || kept.bytes > HALF_BYTES {
        (kept.old, kept.bytes) = (std::mem::take(&mut kept.new), 0);
    }
    Glyph {
        file: PICTURED,
        id,
        cut: Cut::default(),
        wide: 0.0,
        ink: [0.0, 0.0, w * k, h * k],
    }
}

pub fn image_of(id: u32) -> Option<Arc<Image>> {
    let lock = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = lock.as_ref()?;
    kept.new.get(&id).or_else(|| kept.old.get(&id)).cloned()
}
