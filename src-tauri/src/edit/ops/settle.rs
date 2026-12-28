use crate::edit::captions::Caption;
use crate::edit::model::{Cut, EditDoc, Speed};
use crate::edit::ops::captions::MIN_CAPTION_MS;
use crate::edit::ops::region::dur_bound;
use crate::edit::ops::timeops::{next_speed_id, normalize_cuts};
use crate::edit::ops::{cues, speech};
use crate::export::remap::{FACTOR_MAX, FACTOR_MIN};

type Span = (u32, u32);

pub(crate) struct Before {
    cuts: Vec<Cut>,
    speed: Vec<Speed>,
    captions: Vec<Caption>,
}

impl Before {
    pub(crate) fn of(doc: &EditDoc) -> Self {
        Self {
            cuts: doc.cuts.clone(),
            speed: doc.speed.clone(),
            captions: doc.captions.clone(),
        }
    }

    // INVARIANT: called once, after the LAST op of a batch. Settling between two ops of one group
    // move merges or trims a block against a neighbour that has not moved yet.
    pub(crate) fn settle(self, doc: &mut EditDoc) {
        if doc.cuts != self.cuts {
            normalize_cuts(doc);
        }
        if doc.speed != self.speed {
            settle_speed(doc, &self.speed);
        }
        if doc.captions != self.captions {
            settle_captions(doc, &self.captions);
        }
        speech::settle(doc);
        cues::settle(doc);
    }
}

fn uncovered(span: Span, taken: &[Speed]) -> Vec<Span> {
    let mut pieces = vec![span];
    for t in taken {
        pieces = pieces
            .into_iter()
            .flat_map(|(a, b)| {
                if t.end_ms <= a || t.start_ms >= b {
                    [(a, b), (b, b)]
                } else {
                    [(a, t.start_ms.max(a)), (t.end_ms.min(b), b)]
                }
            })
            .filter(|(a, b)| a < b)
            .collect();
    }
    pieces
}

fn settle_speed(doc: &mut EditDoc, was: &[Speed]) {
    let hi = dur_bound(doc);
    let edited = |s: &Speed| {
        !was.iter()
            .any(|w| (&w.id, w.start_ms, w.end_ms) == (&s.id, s.start_ms, s.end_ms))
    };
    let (mut newest, mut older): (Vec<Speed>, Vec<Speed>) =
        std::mem::take(&mut doc.speed).into_iter().partition(edited);
    newest.reverse();
    older.sort_by_key(|s| s.start_ms);
    for s in newest.into_iter().chain(older) {
        let factor = s.factor.clamp(FACTOR_MIN as f32, FACTOR_MAX as f32);
        let span = (s.start_ms.min(hi), s.end_ms.min(hi));
        for (i, (start_ms, end_ms)) in uncovered(span, &doc.speed).into_iter().enumerate() {
            let id = if i == 0 { s.id.clone() } else { String::new() };
            doc.speed.push(Speed {
                id,
                start_ms,
                end_ms,
                factor,
            });
        }
    }
    doc.speed.sort_by_key(|s| s.start_ms);
    for i in 0..doc.speed.len() {
        if doc.speed[i].id.is_empty() {
            doc.speed[i].id = next_speed_id(doc);
        }
    }
}

fn span(c: &Caption) -> Span {
    (c.start_ms, c.end_ms)
}

fn settle_captions(doc: &mut EditDoc, was: &[Caption]) {
    let edited: Vec<String> = doc
        .captions
        .iter()
        .filter(|c| !was.iter().any(|w| w.id == c.id && span(w) == span(c)))
        .map(|c| c.id.clone())
        .collect();
    for id in edited {
        if make_room(&mut doc.captions, &id) {
            continue;
        }
        match was.iter().find(|w| w.id == id) {
            Some(w) => {
                let c = doc.captions.iter_mut().find(|c| c.id == id).unwrap();
                (c.start_ms, c.end_ms) = span(w);
                c.words = w.words.clone();
            }
            None => doc.captions.retain(|c| c.id != id),
        }
    }
    separate(&mut doc.captions);
}

fn make_room(caps: &mut [Caption], id: &str) -> bool {
    let Some(i) = caps.iter().position(|c| c.id == id) else {
        return true;
    };
    let (s, e) = span(&caps[i]);
    let keep = |(a, b): Span| MIN_CAPTION_MS.min(b.saturating_sub(a));
    let (mut lo, mut hi) = (0, u32::MAX);
    for (j, o) in caps.iter().enumerate() {
        if j != i && o.start_ms < s {
            lo = lo.max(o.start_ms + keep(span(o)));
        } else if j != i {
            hi = hi.min(o.end_ms - keep(span(o)));
        }
    }
    let least = keep((s, e));
    if hi < lo.saturating_add(least) {
        return false;
    }
    let from = s.max(lo).min(hi - least);
    let to = e.max(from + least).min(hi);
    for (j, o) in caps.iter_mut().enumerate() {
        if j == i {
            (o.start_ms, o.end_ms) = (from, to);
        } else if o.start_ms < s {
            o.end_ms = o.end_ms.min(from);
        } else {
            o.start_ms = o.start_ms.max(to);
        }
    }
    true
}

pub(crate) fn separate(caps: &mut [Caption]) {
    caps.sort_by_key(span);
    let mut i = 0;
    while i + 1 < caps.len() {
        let ((a0, a1), (b0, b1)) = (span(&caps[i]), span(&caps[i + 1]));
        if b0 > a0 || a1 <= b0 {
            caps[i].end_ms = a1.min(b0);
            i += 1;
            continue;
        }
        let at = if b1 > a1 { a1 } else { a0 + (a1 - a0) / 2 };
        caps[i].end_ms = at;
        caps[i + 1].start_ms = at;
        caps[i + 1..].sort_by_key(span);
        i += usize::from(at == a0);
    }
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "settle_captions_tests.rs"]
mod captions_tests;
