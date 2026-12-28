use super::draw::field::inside;
use super::draw::outline::outline;
use crate::export::looks::ink::letters::fonts::Glyph;

const EM: f32 = 96.0;
// A dot is about as wide as it is high.
const DOT: std::ops::Range<f32> = 0.6..1.7;

// An opening of a letter, such as the inside of an O, or a dot of it, such as that of an i. `at` is its box in
// ems from the start of the baseline, and `room` how large a circle in it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub at: [f32; 4],
    pub room: f32,
    pub ink: bool,
}

struct Spot {
    ink: bool,
    many: usize,
    // It touches the paper around the letter, so it is no opening.
    open: bool,
    on: [usize; 4],
}

// Everything in one piece: the ink and the paper of a letter, with a row of paper all around it.
fn spots(full: &[bool], [w, h]: [usize; 2]) -> Vec<Spot> {
    let mut seen = vec![false; full.len()];
    let mut out = Vec::new();
    for from in 0..full.len() {
        if std::mem::replace(&mut seen[from], true) {
            continue;
        }
        let mut s = Spot {
            ink: full[from],
            many: 0,
            open: false,
            on: [w, h, 0, 0],
        };
        let mut next = vec![from];
        while let Some(i) = next.pop() {
            let (x, y) = (i % w, i / w);
            s.many += 1;
            s.open |= x == 0 || y == 0 || x + 1 == w || y + 1 == h;
            s.on = [
                s.on[0].min(x),
                s.on[1].min(y),
                s.on[2].max(x + 1),
                s.on[3].max(y + 1),
            ];
            let near = [
                (x > 0, i.wrapping_sub(1)),
                (x + 1 < w, i + 1),
                (y > 0, i.wrapping_sub(w)),
                (y + 1 < h, i + w),
            ];
            for (_, j) in near.into_iter().filter(|n| n.0) {
                if full[j] == s.ink && !std::mem::replace(&mut seen[j], true) {
                    next.push(j);
                }
            }
        }
        out.push(s);
    }
    out
}

// The largest opening or dot of a letter, if it has one.
pub fn hole(g: &Glyph) -> Option<Hole> {
    if g.empty() {
        return None;
    }
    let [x0, y0, x1, y1] = g.ink.map(|v| v * EM);
    let from = [x0 - 1.0, y0 - 1.0];
    let size = [x1 - x0, y1 - y0].map(|v| v.ceil().clamp(1.0, 512.0) as usize + 2);
    let all = spots(&inside(&outline(g, EM), from, size), size);
    let most = all.iter().filter(|s| s.ink).map(|s| s.many).max()?;
    let own = all.iter().filter_map(|s| {
        let [a, b, c, d] = s.on.map(|v| v as f32);
        let (wide, high) = (c - a, d - b);
        let good = match s.ink {
            true => s.many < most && DOT.contains(&(wide / high)),
            false => !s.open,
        };
        let full = s.many as f32 / (wide * high) * 4.0 / std::f32::consts::PI;
        good.then(|| Hole {
            at: [a + from[0], b + from[1], c + from[0], d + from[1]].map(|v| v / EM),
            room: wide.min(high) / 2.0 * full.min(1.0) / EM,
            ink: s.ink,
        })
    });
    own.max_by(|a, b| a.room.total_cmp(&b.room))
}

#[cfg(test)]
#[path = "hole_tests.rs"]
mod tests;
