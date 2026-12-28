use crate::sound::film::mix::speech::{levels, PER_SEC};
use crate::sound::RATE;

const SLICE_MS: u32 = 1000 / PER_SEC as u32;
// A voice made by a computer has no noise of a room, so even the end of a word lies well above this.
const BELOW: f32 = 32.0;
const FAINTEST: f32 = -58.0;

// How loud a sentence is at each hundredth of a second, and what of that is somebody speaking.
pub struct Levels {
    loud: Vec<bool>,
}

impl Levels {
    pub fn of(x: &[f32]) -> Self {
        let all = levels(x, RATE);
        let mut sorted = all.clone();
        sorted.sort_by(f32::total_cmp);
        let top = sorted.get(sorted.len() * 95 / 100).copied();
        let gate = (top.unwrap_or(0.0) - BELOW).max(FAINTEST);
        Self {
            loud: all.into_iter().map(|v| v > gate).collect(),
        }
    }

    // Where the first word begins and the last one ends.
    pub fn span(&self) -> (u32, u32) {
        let first = self.loud.iter().position(|l| *l).unwrap_or(0);
        let last = self.loud.iter().rposition(|l| *l);
        let last = last.map_or(self.loud.len(), |i| i + 1);
        (first as u32 * SLICE_MS, last as u32 * SLICE_MS)
    }

    // When the last sound before `to` ends, not looking further back than `from`.
    pub fn quiet_before(&self, from: u32, to: u32) -> u32 {
        let (a, b) = (from / SLICE_MS, (to / SLICE_MS).min(self.loud.len() as u32));
        let last = (a..b).rev().find(|i| self.loud[*i as usize]);
        last.map_or(from, |i| ((i + 1) * SLICE_MS).min(to))
    }

    // The stretches of sound between silences of at least `gap` ms.
    pub fn stretches(&self, gap: u32) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for (i, _) in self.loud.iter().enumerate().filter(|(_, l)| **l) {
            let at = i as u32 * SLICE_MS;
            match out.last_mut() {
                Some(last) if at - last.1 < gap => last.1 = at + SLICE_MS,
                _ => out.push((at, at + SLICE_MS)),
            }
        }
        out
    }
}
