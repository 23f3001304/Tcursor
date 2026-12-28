use super::levels::Levels;
use crate::make::voice::text::{pauses, weight, Token};

// A silence of this many ms is a pause. The closed lips of a "p" are shorter.
const PAUSE_MS: u32 = 130;
// What it costs when a pause falls between two words without a comma.
const ODD_PAUSE: f32 = 0.8;
// What it costs when a voice runs over a comma.
const RUN_OVER: f32 = 0.05;

// Which words begin after a pause, and when, from nothing but the sound and the text: the words are laid over
// the stretches of sound so that each lasts about as long as its words need, and pauses fall on commas.
pub fn phrases(words: &[Token], sound: &Levels) -> Vec<Option<u32>> {
    let mut parts = sound.stretches(PAUSE_MS);
    while parts.len() > words.len() {
        let short = |i: &usize| parts[i + 1].0 - parts[*i].1;
        let Some(i) = (0..parts.len() - 1).min_by_key(short) else {
            break;
        };
        parts[i].1 = parts.remove(i + 1).1;
    }
    let mut out = vec![None; words.len()];
    if words.is_empty() || parts.is_empty() {
        return out;
    }
    let long = |p: &(u32, u32)| (p.1 - p.0) as f32 / 1000.0;
    let whole: f32 = parts.iter().map(long).sum();
    let all: f32 = words.iter().map(|w| weight(w.text)).sum();
    let cost = |part: &(u32, u32), from: usize, to: usize| {
        let needs = words[from..to].iter().map(|w| weight(w.text)).sum::<f32>() / all * whole;
        let off = (needs - long(part)) / (0.25 + long(part));
        let odd = to < words.len() && !pauses(words[to - 1].text);
        let over = words[from..to - 1]
            .iter()
            .filter(|w| pauses(w.text))
            .count();
        off * off + if odd { ODD_PAUSE } else { 0.0 } + RUN_OVER * over as f32
    };
    // best[k][n]: the least cost of laying the first n words over the first k stretches, and where the last begins.
    let n = words.len();
    let mut best = vec![vec![(f32::INFINITY, 0); n + 1]; parts.len() + 1];
    best[0][0].0 = 0.0;
    for (k, part) in parts.iter().enumerate() {
        for to in k + 1..=n {
            for from in k..to {
                let sum = best[k][from].0 + cost(part, from, to);
                if sum < best[k + 1][to].0 {
                    best[k + 1][to] = (sum, from);
                }
            }
        }
    }
    let mut to = n;
    for k in (0..parts.len()).rev() {
        to = best[k + 1][to].1;
        out[to] = Some(parts[k].0);
    }
    out
}
