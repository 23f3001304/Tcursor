use super::cut::Cut;
use super::Glyph;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type P = [f32; 2];
pub type Edges = Arc<Vec<[P; 2]>>;

// In place of a font's number: an outline that somebody drew, handled like a letter.
pub const DRAWN: u8 = 253;

#[derive(Default)]
struct Kept {
    new: HashMap<u32, Edges>,
    old: HashMap<u32, Edges>,
}

const HALF: usize = 3000;
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn number(edges: &[[P; 2]]) -> u32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in edges.iter().flatten().flatten() {
        h = (h ^ v.to_bits() as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h ^ (h >> 32)) as u32
}

// An outline as straight pieces, in ems, as a letter. INVARIANT: its number follows from its shape alone, so the
// numbers of the atlases do too. One that nobody drew for a long time is forgotten, and known again when
// it is drawn the next time.
pub fn drawn(edges: Vec<[P; 2]>) -> Glyph {
    let far = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let ink = edges.iter().flatten().fold(far, |b, [x, y]| {
        [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)]
    });
    let id = number(&edges);
    let mut lock = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = lock.get_or_insert_default();
    if !kept.new.contains_key(&id) {
        let own = kept.old.remove(&id).unwrap_or_else(|| Arc::new(edges));
        kept.new.insert(id, own);
        if kept.new.len() > HALF {
            kept.old = std::mem::take(&mut kept.new);
        }
    }
    Glyph {
        file: DRAWN,
        id,
        cut: Cut::default(),
        wide: 0.0,
        ink: if ink[2] > ink[0] { ink } else { [0.0; 4] },
    }
}

pub fn edges_of(id: u32) -> Option<Edges> {
    let lock = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = lock.as_ref()?;
    kept.new.get(&id).or_else(|| kept.old.get(&id)).cloned()
}
