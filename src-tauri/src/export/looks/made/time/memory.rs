use crate::edit::look::Look;
use crate::edit::made::Made;
use crate::export::looks::made::Drawn;
use crate::export::looks::plan::numbers::{row, U};
use crate::export::looks::plan::told::Told;
use std::hash::{DefaultHasher, Hash, Hasher};

// How many pictures of the past lie on the graphics card for one effect.
// INVARIANT: the same number as `KEPT` in `asks.wgsl`. It is `PARTS` and the two that lie around both ends.
pub const KEPT: usize = 14;
const PARTS: f32 = 12.0;
const LEAST: f32 = 1.0 / 60.0;
// The rows behind those of the sheets and the words: the flash, the time since the effect began, the time between two
// kept pictures and whether pixels are drawn from four, then the number of the newest kept picture.
const MEMORY: usize = 22;

// The pictures an effect looks back at: whose they are, how far apart, and which is the newest one now.
// Number n is the picture `n * gap` seconds after the effect began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Past {
    pub who: u64,
    pub gap: f32,
    pub newest: usize,
}

// What the parts of an effect hand on to each other besides the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keeps {
    pub past: Option<Past>,
    // The first part: the picture that is kept is the one it begins with.
    pub begins: bool,
    // A later part asks for the picture the effect began with.
    pub leaves: bool,
    pub asks: bool,
}

pub fn gap(m: &Made) -> Option<f32> {
    m.looks_back().then(|| (m.past / PARTS).max(LEAST))
}

fn number(run: f32, gap: f32) -> usize {
    (run / gap + 1e-3).floor().max(0.0) as usize
}

fn past(look: &Look, m: &Made, run: f32) -> Option<Past> {
    let gap = gap(m)?;
    let mut who = DefaultHasher::new();
    let start = if look.whole { 0 } else { look.start_ms };
    (&look.id, start, gap.to_bits()).hash(&mut who);
    Some(Past {
        who: who.finish(),
        gap,
        newest: number(run, gap),
    })
}

pub fn keeps(t: &Told, m: &Made, nth: usize) -> Keeps {
    let asks = |i: usize| m.parts[i].asks_for_before();
    let begins = nth == 0;
    Keeps {
        past: past(t.live.look, m, t.live.run),
        begins,
        leaves: begins && (1..m.parts.len()).any(asks),
        asks: !begins && asks(nth),
    }
}

// The output frames before `out_ms` whose pictures an effect looks back at from there. `start_ms` is when it began.
pub fn frames(m: &Made, start_ms: u32, out_ms: u32, fps: u64) -> Vec<usize> {
    let Some(gap) = gap(m) else {
        return Vec::new();
    };
    let ms = |j: usize| (j as u64 * 1000 / fps) as u32;
    let run = |ms: u32| ms.saturating_sub(start_ms) as f32 / 1000.0;
    let last = (out_ms as u64 * fps / 1000) as usize;
    let now = run(ms(last));
    let first = |n: usize| {
        let mut j = ((start_ms as f32 / 1000.0 + n as f32 * gap) * fps as f32) as usize;
        while ms(j) < start_ms || number(run(ms(j)), gap) < n {
            j += 1;
        }
        j
    };
    let all = number((now - m.past).max(0.0), gap)..=number(now, gap);
    let mut all: Vec<usize> = all.map(first).filter(|j| *j < last).collect();
    all.dedup();
    all
}

pub fn rows(u: &mut U, t: &Told, m: &Made, d: &Drawn, all: &[f32]) {
    let clean = match (d.sheets, d.frame.first()) {
        (None, Some(Some(f))) => f.eval(all),
        _ => 0.0,
    };
    let past = past(t.live.look, m, t.live.run);
    let (gap, newest) = past.map_or((0.0, 0), |p| (p.gap, p.newest));
    u.0[row::PTS + MEMORY] = [t.flash, t.live.run, gap, clean];
    u.0[row::PTS + MEMORY + 1] = [newest as f32, 0.0, 0.0, 0.0];
}

#[cfg(test)]
#[path = "memory_tests.rs"]
mod tests;
