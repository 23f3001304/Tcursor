mod heard;
mod levels;
mod phrases;

pub use heard::matched;
pub use levels::Levels;
pub use phrases::phrases;

use super::text::{weight, Token};
use crate::edit::captions::CaptionWord;

// The shortest a word is shown for.
const LEAST_MS: u32 = 40;

// Where each word begins, from what a voice said about it: the letter and the millisecond.
pub fn marked(words: &[Token], marks: &[(usize, u32)]) -> Vec<Option<u32>> {
    let own = |i: usize| {
        let to = words.get(i + 1).map_or(usize::MAX, |w| w.at);
        let first = marks.iter().filter(|m| (words[i].at..to).contains(&m.0));
        first.map(|m| m.1).min()
    };
    (0..words.len()).map(own).collect()
}

// All words with their times. Where the beginning is not known the words share the sound between their
// neighbours by how long they are, and each ends where it is quiet before the next one.
pub fn filled(words: &[Token], known: &[Option<u32>], sound: &Levels) -> Vec<CaptionWord> {
    let (first, last) = sound.span();
    let mut starts: Vec<u32> = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let from = known[i].unwrap_or(first).clamp(first, last);
        let from = starts.last().map_or(from, |s| from.max(*s));
        let next = (i + 1..words.len()).find(|k| known[*k].is_some());
        let to = next.and_then(|k| known[k]).map_or(last, |t| t.min(last));
        let to = sound.quiet_before(from, to.max(from));
        let run = i..next.unwrap_or(words.len());
        let all: f32 = run.clone().map(|k| weight(words[k].text)).sum();
        let mut done = 0.0;
        for k in run.clone() {
            starts.push(from + ((to - from) as f32 * done / all) as u32);
            done += weight(words[k].text);
        }
        i = run.end;
    }
    (0..words.len())
        .map(|i| {
            let next = starts.get(i + 1).copied().unwrap_or(last);
            let end = sound.quiet_before(starts[i], next.max(starts[i]));
            CaptionWord {
                start_ms: starts[i],
                end_ms: end.max(starts[i] + LEAST_MS),
                text: words[i].text.into(),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "times_tests.rs"]
mod tests;
