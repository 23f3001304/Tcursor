use crate::edit::captions::{Caption, CaptionWord};
use crate::edit::look::Look;
use crate::edit::model::{EditDoc, Trim};
use crate::edit::scene::{edges, Edge};
use crate::export::remap::TimeMap;

fn words_in(map: &TimeMap, c: &Caption, piece: (u32, u32), only: bool) -> Vec<CaptionWord> {
    let heard: Vec<Option<(u32, u32)>> = c
        .words
        .iter()
        .map(|w| {
            map.out_spans(w.start_ms, w.end_ms)
                .into_iter()
                .find(|(s, e)| only || (*s < piece.1 && *e > piece.0))
        })
        .collect();
    let mut next = if heard.iter().any(Option::is_some) {
        piece.1
    } else {
        piece.0
    };
    // INVARIANT: every word stays in the list. A word's place in it is its place in the caption's
    // text, so one that is cut out takes no time and shares the start of the next word heard.
    let mut words: Vec<CaptionWord> = c
        .words
        .iter()
        .zip(heard)
        .rev()
        .map(|(w, at)| {
            let (start_ms, end_ms) = at.unwrap_or((next, next));
            next = start_ms;
            CaptionWord {
                start_ms,
                end_ms,
                text: w.text.clone(),
            }
        })
        .collect();
    words.reverse();
    words
}

// INVARIANT: pieces that touch on the output clock stay one block. A cut inside a look would
// otherwise play its entrance a second time.
fn looks_on(map: &TimeMap, looks: &[Look], edges: &[Edge]) -> Vec<Look> {
    let mut out = Vec::new();
    for k in looks {
        let mut spans = if k.whole {
            vec![(0, map.out_dur_ms())]
        } else {
            map.out_spans(k.start_ms, k.end_ms)
        };
        spans.sort_unstable();
        let mut joined: Vec<(u32, u32)> = Vec::new();
        for (s, e) in spans {
            match joined.last_mut() {
                Some(last) if s <= last.1 + 1 => last.1 = last.1.max(e),
                _ => joined.push((s, e)),
            }
        }
        out.extend(joined.into_iter().map(|span| {
            let own = |start_ms, end_ms, flush| Look {
                start_ms,
                end_ms,
                flush,
                ..k.clone()
            };
            let (span, flush) = match k.whole {
                true => (span, (false, false)),
                false => Edge::fit(edges, span),
            };
            own(span.0, span.1, flush)
        }));
    }
    out
}

pub fn remap_doc(doc: &EditDoc, map: &TimeMap) -> EditDoc {
    let mut out = doc.clone();
    out.zooms = doc
        .zooms
        .iter()
        .flat_map(|z| {
            map.out_spans(z.start_ms, z.end_ms)
                .into_iter()
                .map(move |(s, e)| {
                    let mut z = z.clone();
                    z.start_ms = s;
                    z.end_ms = e;
                    z
                })
        })
        .collect();
    out.layout = doc
        .layout
        .iter()
        .flat_map(|l| {
            map.out_spans(l.start_ms, l.end_ms)
                .into_iter()
                .map(move |(s, e)| {
                    let mut l = l.clone();
                    l.start_ms = s;
                    l.end_ms = e;
                    l
                })
        })
        .collect();
    out.effects = doc
        .effects
        .iter()
        .flat_map(|f| {
            map.out_spans(f.start_ms, f.end_ms)
                .into_iter()
                .map(move |(s, e)| {
                    let mut f = f.clone();
                    f.start_ms = s;
                    f.end_ms = e;
                    f
                })
        })
        .collect();
    out.looks = looks_on(map, &doc.looks, &edges(doc, map));
    out.captions = doc
        .captions
        .iter()
        .flat_map(|c| {
            let pieces = map.out_spans(c.start_ms, c.end_ms);
            let only = pieces.len() == 1;
            pieces.into_iter().map(move |(s, e)| Caption {
                start_ms: s,
                end_ms: e,
                words: words_in(map, c, (s, e), only),
                ..c.clone()
            })
        })
        .collect();
    out.texts = doc
        .texts
        .iter()
        .flat_map(|x| {
            map.out_spans(x.start_ms, x.end_ms)
                .into_iter()
                .map(move |(s, e)| {
                    let mut x = x.clone();
                    x.start_ms = s;
                    x.end_ms = e;
                    x
                })
        })
        .collect();
    out.camera_moves = doc
        .camera_moves
        .iter()
        .map(|m| {
            let mut m = m.clone();
            m.t_ms = map.out_of(m.t_ms);
            m
        })
        .collect();
    out.trim = Trim::default();
    out.cuts.clear();
    out.clips.clear();
    out.speed.clear();
    // Sounds are laid on the clock of the film by `sound::film`, each by its strongest moment.
    out.sounds.clear();
    out.clip_ms = map.out_dur_ms();
    out
}

#[cfg(test)]
#[path = "remap_doc_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "remap_looks_tests.rs"]
mod looks_tests;
