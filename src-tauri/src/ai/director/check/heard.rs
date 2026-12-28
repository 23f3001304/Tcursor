use super::{during, place};
use crate::ai::director::draft::time::Clock;
use crate::edit::model::EditDoc;
use crate::edit::sound::SoundItem;
use crate::export::looks::catalog::Place;
use crate::sound::catalog;

const FAST_MS: u32 = 500;
const FAST_MOVES: usize = 3;
// So many sounds, each this close to the one before, are a rattle.
const ROW: usize = 6;
const CLOSE_MS: u32 = 1_250;

fn audible(doc: &EditDoc) -> impl Iterator<Item = &SoundItem> {
    doc.sounds.iter().filter(|s| !s.muted && s.gain > 0.0)
}

pub fn silent(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let seen = |from: u32, to: u32| clock.shown_ms(from, to) > 0;
    let zooms = doc
        .zooms
        .iter()
        .filter(|z| (1..=FAST_MS).contains(&z.zoom_in_ms) && seen(z.start_ms, z.end_ms));
    let changes = doc
        .looks
        .iter()
        .filter(|k| !k.whole && place(k) == Some(Place::Cut) && seen(k.start_ms, k.end_ms));
    let moves = zooms.count() + changes.count();
    if moves < FAST_MOVES || audible(doc).next().is_some() {
        return Vec::new();
    }
    vec![format!(
        "There are {moves} fast moves and no sound at all. A film to be shown wants quiet music and a whoosh on the strongest of them: how_to sound. Leave it silent when the user asked for a plain or a silent video."
    )]
}

// INVARIANT: how close sounds are is measured in the FINISHED video, where a part that plays fast brings
// them together.
pub fn rattling(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let struck = |s: &&SoundItem| catalog::effect(&s.kind).is_some_and(|e| !e.fills);
    let all = audible(doc).filter(struck);
    let mut at: Vec<(u32, u32)> = all
        .filter_map(|s| Some((clock.finished_at(s.start_ms)?, s.start_ms)))
        .collect();
    at.sort_unstable();
    let rows = at.chunk_by(|a, b| b.0 - a.0 <= CLOSE_MS);
    let long = rows.filter(|r| r.len() >= ROW);
    long.map(|r| {
        format!(
            "There are {} sounds {}, about one every second. That tires the ear: keep the two or three that belong to what matters, and let the others go.",
            r.len(),
            during((r[0].1, r[r.len() - 1].1))
        )
    })
    .collect()
}

#[cfg(test)]
#[path = "heard_tests.rs"]
mod tests;
