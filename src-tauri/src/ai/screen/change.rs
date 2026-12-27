use super::{Area, Screen, Sort, Thing};
use crate::ai::director::eyes::Frame;

const COLS: usize = 120;
const ROWS: usize = 68;
// A colour step that the eye takes for a change, and how many samples of a cell have to make it.
const STEP: u8 = 14;
const SAMPLES: usize = 3;
// A part that changed is said as the surface around it when that is not much larger.
const AROUND: f32 = 1.7;
// A surface this small, such as a button or a row, is always said as a whole.
const SMALL: f32 = 0.03;

fn cells(a: &Frame, b: &Frame) -> Vec<bool> {
    let (w, h) = (a.w as usize, a.h as usize);
    let mut hits = vec![0usize; COLS * ROWS];
    // Every pixel of a small picture, every other one of a large one.
    let step = if w * h > COLS * ROWS * 64 { 2 } else { 1 };
    for y in (0..h).step_by(step) {
        for x in (0..w).step_by(step) {
            let i = (y * w + x) * 4;
            if (0..3).any(|c| a.px[i + c].abs_diff(b.px[i + c]) > STEP) {
                hits[y * ROWS / h * COLS + x * COLS / w] += 1;
            }
        }
    }
    hits.into_iter().map(|n| n >= SAMPLES).collect()
}

// Where two pictures of the same size differ, as few parts as there are, largest first.
pub fn change(a: &Frame, b: &Frame) -> Vec<Area> {
    if (a.w, a.h) != (b.w, b.h) {
        return vec![super::ALL];
    }
    let on = cells(a, b);
    let mut seen = vec![false; on.len()];
    let mut out: Vec<Area> = Vec::new();
    for first in 0..on.len() {
        if !on[first] || seen[first] {
            continue;
        }
        let (mut left, mut part) = (vec![first], None::<Area>);
        seen[first] = true;
        while let Some(i) = left.pop() {
            let (c, r) = (i % COLS, i / COLS);
            let cell = Area::of([
                c as f32 / COLS as f32,
                r as f32 / ROWS as f32,
                1.0 / COLS as f32,
                1.0 / ROWS as f32,
            ]);
            part = Some(part.map_or(cell, |p| p.with(&cell)));
            // Over a gap of one cell, so that the letters of a word stay one part.
            for y in r.saturating_sub(2)..(r + 3).min(ROWS) {
                for x in c.saturating_sub(2)..(c + 3).min(COLS) {
                    let n = y * COLS + x;
                    if on[n] && !seen[n] {
                        seen[n] = true;
                        left.push(n);
                    }
                }
            }
        }
        out.extend(part);
    }
    out.sort_by(|a, b| b.size().total_cmp(&a.size()));
    out
}

// A part that changed, said as the thing that is there now.
pub fn named(part: &Area, now: &Screen) -> Thing {
    let around = now.things.iter().filter(|t| {
        part.inside(&t.at) > 0.85
            && t.at.size() < (part.size() * AROUND).max(SMALL)
            && t.sort != Sort::Words
    });
    if let Some(t) = around.min_by(|a, b| a.at.size().total_cmp(&b.at.size())) {
        return t.clone();
    }
    let within: Vec<&Thing> = now
        .things
        .iter()
        .filter(|t| t.at.inside(part) > 0.6 || (t.sort == Sort::Words && part.inside(&t.at) > 0.6))
        .collect();
    let at = within.iter().fold(*part, |a, t| a.with(&t.at));
    let said: Vec<&str> = within
        .iter()
        .filter(|t| t.sort == Sort::Words && !t.name.is_empty())
        .map(|t| t.name.as_str())
        .take(3)
        .collect();
    let sort = match within.len() {
        1 => within[0].sort,
        _ => Sort::Words,
    };
    Thing {
        at,
        sort,
        name: said.join(", "),
    }
}

#[cfg(test)]
#[path = "change_tests.rs"]
mod tests;
