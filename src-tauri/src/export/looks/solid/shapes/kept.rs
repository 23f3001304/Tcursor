use super::super::scene::Mesh;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

// How many corners are kept at most, over all shapes.
const MOST: usize = 3_000_000;

#[derive(Default)]
struct Shelf {
    all: HashMap<Vec<u32>, (Arc<Mesh>, u64)>,
    corners: usize,
    clock: u64,
}

fn shelf() -> &'static Mutex<Shelf> {
    static SHELF: OnceLock<Mutex<Shelf>> = OnceLock::new();
    SHELF.get_or_init(Default::default)
}

// A shape that was made from the same numbers before is not made again. The shapes that nobody
// asked for the longest go first when there are too many.
pub fn kept(kind: u32, numbers: &[f32], make: impl FnOnce() -> Mesh) -> Arc<Mesh> {
    let key: Vec<u32> = std::iter::once(kind)
        .chain(numbers.iter().map(|v| v.to_bits()))
        .collect();
    {
        let mut s = shelf().lock().unwrap_or_else(|e| e.into_inner());
        s.clock += 1;
        let now = s.clock;
        if let Some((m, used)) = s.all.get_mut(&key) {
            *used = now;
            return m.clone();
        }
    }
    let made = Arc::new(make());
    let mut s = shelf().lock().unwrap_or_else(|e| e.into_inner());
    let now = s.clock;
    if s.all.insert(key, (made.clone(), now)).is_none() {
        s.corners += made.points.len();
    }
    while s.corners > MOST && s.all.len() > 1 {
        let oldest = s
            .all
            .iter()
            .min_by_key(|(_, (_, used))| *used)
            .map(|(k, _)| k.clone());
        let Some((m, _)) = oldest.and_then(|k| s.all.remove(&k)) else {
            break;
        };
        s.corners -= m.points.len();
    }
    made
}

// A size that can be drawn: never below nothing, never without end.
pub fn sound(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1e4)
    } else {
        0.0
    }
}
