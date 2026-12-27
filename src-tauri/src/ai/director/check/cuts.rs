use super::{called, place};
use crate::ai::director::draft::time::{say, Clock};
use crate::ai::director::draft::workspace::Workspace;
use crate::edit::look::Look;
use crate::export::looks::catalog::Place;
use crate::export::looks::plan::live::covers;

const FRAME_MS: u32 = 17;
const FLASH_MS: u32 = 400;

// The recorded moments that stand still in a change-over or lie right at a cut, with whose they are.
fn edges(w: &Workspace) -> Vec<(String, u32)> {
    let clock = w.clock();
    let looks = w.draft.looks.iter().filter(|k| !k.whole);
    let held = looks
        .filter(|k| place(k) == Some(Place::Cut))
        .filter_map(|k| {
            let out = clock.nearest(k.start_ms)?.checked_sub(FRAME_MS)?;
            Some((called(k), clock.recorded_at(out)))
        });
    let cuts = w.draft.cuts.iter().flat_map(|c| {
        let ends = [c.start_ms.saturating_sub(FRAME_MS), c.end_ms];
        ends.map(|t| (c.id.clone(), t))
    });
    let mut all: Vec<(String, u32)> = Vec::new();
    for (id, t) in held.chain(cuts) {
        if !all.iter().any(|a| a.1.abs_diff(t) <= FRAME_MS) {
            all.push((id, t));
        }
    }
    all
}

pub fn halfway(w: &mut Workspace) -> Vec<String> {
    let mut out = Vec::new();
    for (id, t) in edges(w) {
        if let Some((from, done)) = w.changing(t) {
            out.push(format!(
                "{id} meets the page at {} s, when the click at {} s has it only half changed, and that half picture is what people see. Move that edge to {1} or just before it, or to {} or later.",
                say(t),
                say(from),
                say(done)
            ));
        }
    }
    out
}

// The app between two pictures of one colour, too short to be more than a flash.
pub fn flashes(looks: &[Look], clock: &Clock) -> Vec<String> {
    let ends = looks.iter().filter(|k| {
        let own = k.made.is_some() && place(k) == Some(Place::Cut);
        !k.whole && (covers(k) || own)
    });
    let after = |k: &Look| {
        let gap = |n: &&Look| n.start_ms > k.end_ms && covers(n) && !n.whole;
        looks.iter().filter(gap).min_by_key(|n| n.start_ms)
    };
    let pairs = ends.filter_map(|k| Some((k, after(k)?)));
    let short = pairs.filter_map(|(k, n)| {
        let gap = clock.shown_ms(k.end_ms, n.start_ms);
        (FRAME_MS..FLASH_MS).contains(&gap).then(|| {
            format!(
                "Between {} and {} the app flashes up for {} s. Let the second start at {} s, right where the first ends.",
                called(k),
                called(n),
                say(gap),
                say(k.end_ms)
            )
        })
    });
    short.collect()
}

#[cfg(test)]
#[path = "cuts_tests.rs"]
mod tests;
