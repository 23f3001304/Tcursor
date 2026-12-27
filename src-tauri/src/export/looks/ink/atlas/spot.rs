use super::draw::field::field;
use super::draw::outline::outline;
use crate::export::looks::ink::letters::fonts::Glyph;
use std::collections::HashMap;
use std::sync::Mutex;

const EM: f32 = 96.0;
const REACH: f32 = 32.0;

// The middle of the largest circle that fits into the ink of a letter, and its radius, in ems from the
// start of the baseline.
pub fn widest(g: &Glyph) -> Option<[f32; 3]> {
    type Known = HashMap<(u8, u32), Option<[f32; 3]>>;
    static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
    if g.empty() {
        return None;
    }
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let known = known.get_or_insert_with(HashMap::new);
    *known.entry((g.file, g.id)).or_insert_with(|| {
        let [x0, y0, x1, y1] = g.ink.map(|v| v * EM);
        let size = [(x1 - x0).ceil(), (y1 - y0).ceil()].map(|v| v.clamp(1.0, 512.0) as usize);
        let f = field(&outline(g, EM), [x0, y0], size, REACH);
        let (i, deep) = f.data.iter().enumerate().max_by_key(|(_, v)| **v)?;
        let r = (*deep as f32 / 255.0 - 0.5) * 2.0 * REACH;
        let at = [
            x0 + (i % size[0]) as f32 + 0.5,
            y0 + (i / size[0]) as f32 + 0.5,
        ];
        (r > 0.0).then_some([at[0] / EM, at[1] / EM, r / EM])
    })
}
