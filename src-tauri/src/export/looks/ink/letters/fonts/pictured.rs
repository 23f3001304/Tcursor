use super::cut::Cut;
use super::Glyph;
use crate::shelf::Image;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// In place of a font's number: a whole picture, handled like an emoji.
pub const PICTURED: u8 = 252;

// How many ems the longer side of a picture is. At the finest grain it then just fits into the atlas.
pub const LONG: f32 = 4.5;

#[derive(Default)]
struct Kept {
    new: HashMap<u32, Arc<Image>>,
    old: HashMap<u32, Arc<Image>>,
}

// As many as can be seen within a few frames.
const HALF: usize = 48;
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
    let id = number(name);
    let [w, h] = image.size.map(|v| v.max(1) as f32);
    let k = LONG / w.max(h);
    let mut lock = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = lock.get_or_insert_default();
    kept.new.insert(id, image);
    if kept.new.len() > HALF {
        kept.old = std::mem::take(&mut kept.new);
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
