use crate::edit::art::view;
use crate::edit::art::when::{Cue, When};
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::edit::scene::{edges, Edge};
use crate::export::remap::TimeMap;
use crate::make::voice::text::bare;

// A word that began this little before the drawing still counts, in ms.
const NEAR_MS: u32 = 60;

// What is said in the film: every word with its time on the clock of the finished film.
struct Film {
    map: TimeMap,
    edges: Vec<Edge>,
    words: Vec<(u32, String)>,
}

impl Film {
    fn of(doc: &EditDoc) -> Self {
        let map = TimeMap::of(doc, doc.clip_ms);
        let mut words = Vec::new();
        for s in &doc.sounds {
            let Some(own) = s.speech.as_deref() else {
                continue;
            };
            let from = map.out_of(s.start_ms);
            words.extend(own.said().map(|w| (from + w.start_ms, w.text)));
        }
        words.sort_by_key(|w| w.0);
        Self {
            edges: edges(doc, &map),
            map,
            words,
        }
    }

    // Where a drawing first stands in the film.
    fn span(&self, k: &Look) -> Option<(u32, u32)> {
        if k.whole {
            return Some((0, self.map.out_dur_ms()));
        }
        let mut all = self.map.out_spans(k.start_ms, k.end_ms).into_iter();
        let mut own = all.next()?;
        for (from, to) in all.take_while(|a| a.0 >= own.0) {
            if from > own.1 + 1 {
                break;
            }
            own.1 = to;
        }
        Some(Edge::fit(&self.edges, own).0)
    }

    fn said(&self, (from, to): (u32, u32)) -> impl Iterator<Item = &(u32, String)> {
        let all = self.words.iter();
        all.filter(move |w| w.0 + NEAR_MS >= from && w.0 < to)
    }

    // The second of the drawing at which the words of a cue begin.
    fn at(&self, cue: &Cue, span: (u32, u32)) -> Option<f32> {
        let want: Vec<String> = cue.say.split_whitespace().map(bare).collect();
        let want: Vec<String> = want.into_iter().filter(|w| !w.is_empty()).collect();
        let all: Vec<(u32, String)> = self.said(span).map(|(t, w)| (*t, bare(w))).collect();
        let fits = |w: &&[(u32, String)]| w.iter().zip(&want).all(|(a, b)| a.1 == *b);
        let first = all
            .windows(want.len().max(1))
            .filter(fits)
            .nth(cue.nth - 1)?;
        let since = first[0].0.saturating_sub(span.0) as f32 / 1000.0;
        Some((since + cue.off).max(0.0))
    }
}

fn waits(art: &mut Art) -> bool {
    let mut any = false;
    art.whens(&mut |w, _| any |= w.cue.is_some());
    any
}

// Sets every moment that waits for a word to when that word is said now. One whose word is gone stays where it was.
pub(crate) fn settle(doc: &mut EditDoc) {
    let mut looks = std::mem::take(&mut doc.looks);
    let mut film = None;
    for k in &mut looks {
        if !k.art.as_deref_mut().is_some_and(waits) {
            continue;
        }
        let film = film.get_or_insert_with(|| Film::of(doc));
        let (Some(span), Some(art)) = (film.span(k), k.art.as_deref_mut()) else {
            continue;
        };
        let len = (span.1 - span.0) as f32 / 1000.0;
        art.whens(&mut |w: &mut When, leaves| {
            let at = w.cue.as_ref().and_then(|cue| film.at(cue, span));
            // A part leaves so many seconds before the end, and it sets off on the word.
            w.secs = at.map_or(w.secs, |at| match leaves {
                Some(secs) => (len - at - secs).max(0.0),
                None => at,
            });
        });
        view::tidy(&mut art.view);
    }
    doc.looks = looks;
}

// A moment that waits for something nobody says while its drawing stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Unsaid {
    pub id: String,
    pub cue: String,
    // What is said there.
    pub said: String,
}

pub fn unsaid(doc: &EditDoc) -> Vec<Unsaid> {
    let (mut out, mut film) = (Vec::new(), None);
    for k in &doc.looks {
        let Some(mut art) = k.art.clone() else {
            continue;
        };
        if !waits(&mut art) {
            continue;
        }
        let film = film.get_or_insert_with(|| Film::of(doc));
        let Some(span) = film.span(k) else { continue };
        art.whens(&mut |w: &mut When, _| {
            let Some(cue) = w.cue.as_ref().filter(|c| film.at(c, span).is_none()) else {
                return;
            };
            let said: Vec<&str> = film.said(span).map(|w| w.1.as_str()).collect();
            out.push(Unsaid {
                id: k.id.clone(),
                cue: cue.to_string(),
                said: said.join(" "),
            });
        });
    }
    out
}

#[cfg(test)]
#[path = "cues_tests.rs"]
mod tests;
