use super::meet;
use crate::ai::director::draft::time::{say, Clock};
use crate::edit::model::EditDoc;
use crate::export::looks::catalog::Place;

// A film that is longer than this has to have more in it than its window.
const FILM_MS: u32 = 12_000;
const MOST: f32 = 0.45;

// Whether somebody makes a film of it: a tidied recording and a tutorial may show the window all the time.
fn film(doc: &EditDoc) -> bool {
    let art = doc.looks.iter().any(|k| !k.whole && k.art.is_some());
    art || doc.clips.iter().any(|c| doc.is_scene(c))
}

// Where something else is seen than the whole window: a scene, a graphic that hides it, the camera close to a
// thing, or the window moved in space.
fn special(doc: &EditDoc) -> Vec<(u32, u32)> {
    let scenes = doc.clips.iter().filter(|c| doc.is_scene(c));
    let mut out: Vec<(u32, u32)> = scenes.map(|c| (c.src_in_ms, c.src_out_ms)).collect();
    out.extend(doc.zooms.iter().map(|z| (z.start_ms, z.end_ms)));
    let looks = doc.looks.iter().filter(|k| {
        let hides = k.art.as_deref().is_some_and(|a| a.behind.hides());
        let own = k.made.is_some() || k.words.is_some();
        let turns = matches!(super::place(k), Some(Place::Depth | Place::Cut));
        !k.whole && (hides || own || turns)
    });
    out.extend(looks.map(|k| (k.start_ms, k.end_ms)));
    out.sort_unstable();
    out
}

// How long the window stands there as a whole and nothing is made of it, in the finished video.
fn alone_ms(doc: &EditDoc, clock: &Clock) -> u32 {
    let all = special(doc);
    let one = |&(from, to): &(u32, u32)| {
        let (mut at, mut out) = (from, 0);
        for s in all.iter().filter_map(|&s| meet(s, (from, to))) {
            out += clock.shown_ms(at, s.0.max(at));
            at = at.max(s.1);
        }
        out + clock.shown_ms(at, to)
    };
    clock.kept().iter().map(one).sum()
}

pub fn window_only(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let (all, alone) = (clock.finished_ms(), alone_ms(doc, clock));
    let much = all > FILM_MS && alone as f32 > all as f32 * MOST;
    let line = || {
        format!(
            "For {} of {} s the whole window just stands there. That is what makes a film look like all the others: go close to one thing, show it on a scene of its own, or leave the time out. A tutorial may stay as it is.",
            say(alone),
            say(all)
        )
    };
    (film(doc) && much).then(line).into_iter().collect()
}

#[cfg(test)]
#[path = "plain_tests.rs"]
mod tests;
