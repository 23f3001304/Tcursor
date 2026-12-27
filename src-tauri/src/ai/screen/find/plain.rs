use crate::ai::director::eyes::Frame;
use crate::ai::screen::{Area, Sort, Thing};

const COLS: usize = 48;
const ROWS: usize = 27;
// How far two pixels of a plain part may differ.
const FLAT: u8 = 26;
const MOST: usize = 3;
const LEAST: f32 = 0.02;

fn busy(f: &Frame, things: &[Thing]) -> Vec<bool> {
    let mut out = vec![false; COLS * ROWS];
    let (w, h) = (f.w as usize, f.h as usize);
    for (i, b) in out.iter_mut().enumerate() {
        let (c, r) = (i % COLS, i / COLS);
        let (x0, x1) = (c * w / COLS, ((c + 1) * w / COLS).min(w));
        let (y0, y1) = (r * h / ROWS, ((r + 1) * h / ROWS).min(h));
        let (mut lo, mut hi) = ([255u8; 3], [0u8; 3]);
        for y in (y0..y1).step_by(2) {
            for x in (x0..x1).step_by(2) {
                let p = &f.px[(y * w + x) * 4..][..3];
                for k in 0..3 {
                    (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
                }
            }
        }
        let cell = Area::of([
            c as f32 / COLS as f32,
            r as f32 / ROWS as f32,
            1.0 / COLS as f32,
            1.0 / ROWS as f32,
        ]);
        let written = things
            .iter()
            .any(|t| t.sort == Sort::Words && t.at.meet(&cell).size() > 0.0);
        *b = written || (0..3).any(|k| hi[k] - lo[k] > FLAT);
    }
    out
}

// The largest rectangle of free cells, by the heights above each row.
fn largest(busy: &[bool]) -> Option<(usize, usize, usize, usize)> {
    let mut high = [0usize; COLS];
    let mut best: Option<(usize, (usize, usize, usize, usize))> = None;
    for r in 0..ROWS {
        for (c, h) in high.iter_mut().enumerate() {
            *h = if busy[r * COLS + c] { 0 } else { *h + 1 };
        }
        for c in 0..COLS {
            let mut low = usize::MAX;
            for e in c..COLS {
                low = low.min(high[e]);
                if low == 0 {
                    break;
                }
                let size = low * (e + 1 - c);
                if best.is_none_or(|b| size > b.0) {
                    best = Some((size, (c, r + 1 - low, e + 1 - c, low)));
                }
            }
        }
    }
    best.map(|b| b.1)
}

pub fn plain(f: &Frame, things: &[Thing]) -> Vec<Area> {
    let mut cells = busy(f, things);
    let mut out = Vec::new();
    while let Some((c, r, w, h)) = largest(&cells).filter(|_| out.len() < MOST) {
        for y in r..r + h {
            cells[y * COLS + c..][..w].fill(true);
        }
        let a = Area::of([
            c as f32 / COLS as f32,
            r as f32 / ROWS as f32,
            w as f32 / COLS as f32,
            h as f32 / ROWS as f32,
        ]);
        if a.size() < LEAST {
            break;
        }
        out.push(a);
    }
    out
}
