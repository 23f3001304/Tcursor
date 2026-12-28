use super::clock::FilmClock;
use crate::edit::sound::SoundItem;
use crate::edit::speech::Speech;
use crate::sound::catalog::{effect, Entry};

// A sound at its place in the film, in seconds. It can begin before the first picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<'a> {
    pub item: &'a SoundItem,
    pub at: f64,
    pub secs: f64,
}

// Shorter than this a piece of music is not worth beginning.
const SHORTEST_MUSIC: f64 = 1.0;

fn length(e: &Entry, s: &SoundItem) -> f64 {
    let own = s.end_ms.saturating_sub(s.start_ms) as f64 / 1000.0;
    own.clamp(e.least as f64, e.most as f64)
}

// INVARIANT: an effect is laid by its strongest moment and keeps its length. That moment belongs to something
// in the picture, so it goes where the picture goes, also through a stretch that is played faster.
fn effects<'a>(s: &'a SoundItem, e: &Entry, clock: &FilmClock) -> Vec<Placed<'a>> {
    if e.fills {
        let all = clock.spans(s.start_ms, s.end_ms).into_iter();
        return all
            .map(|(a, b)| Placed {
                item: s,
                at: a,
                secs: (b - a).clamp(e.least as f64, e.most as f64),
            })
            .collect();
    }
    let secs = length(e, s);
    let to_hit = secs * e.hit as f64;
    let hit = s.start_ms + (to_hit * 1000.0).round() as u32;
    let all = clock.places(hit).into_iter();
    all.map(|t| Placed {
        item: s,
        at: t - to_hit,
        secs,
    })
    .collect()
}

fn music<'a>(s: &'a SoundItem, clock: &FilmClock) -> Option<Placed<'a>> {
    let (from, to) = if s.whole {
        (0.0, clock.secs())
    } else {
        let all = clock.spans(s.start_ms, s.end_ms);
        let first = all.iter().map(|a| a.0).fold(f64::MAX, f64::min);
        (first, all.iter().map(|a| a.1).fold(0.0, f64::max))
    };
    (to - from >= SHORTEST_MUSIC).then_some(Placed {
        item: s,
        at: from,
        secs: to - from,
    })
}

// INVARIANT: speech keeps its own pace whatever the picture does. When its beginning was cut out of the film it sets
// off where the picture goes on.
fn speech<'a>(s: &'a SoundItem, own: &Speech, clock: &FilmClock) -> Vec<Placed<'a>> {
    let mut all = clock.places(s.start_ms);
    if all.is_empty() {
        let shown = clock.spans(s.start_ms, s.end_ms);
        all.extend(shown.first().map(|a| a.0));
    }
    let secs = own.long_ms() as f64 / 1000.0;
    all.into_iter()
        .map(|at| Placed { item: s, at, secs })
        .collect()
}

pub fn placed<'a>(sounds: &'a [SoundItem], clock: &FilmClock) -> Vec<Placed<'a>> {
    let heard = sounds.iter().filter(|s| !s.muted && s.gain > 0.0);
    heard
        .flat_map(|s| {
            if s.is_music() {
                return music(s, clock).into_iter().collect();
            }
            if let Some(own) = s.speech.as_deref() {
                return speech(s, own, clock);
            }
            effect(&s.kind).map_or_else(Vec::new, |e| effects(s, e, clock))
        })
        .collect()
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
