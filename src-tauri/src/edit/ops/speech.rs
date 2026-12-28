use super::ids::{next_caption_id, next_sound_id};
use super::region::{auto_layer, dur_bound};
use super::sounds::SoundChange;
use crate::asr::group::{group_words, GroupLimits};
use crate::edit::captions::{Caption, CaptionWord};
use crate::edit::model::EditDoc;
use crate::edit::sound::SoundItem;
use crate::edit::speech::{plain_file, Speech, SPEECH};
use crate::export::remap::TimeMap;
use crate::make::voice::{text::tokens, times::matched};

// The least that can be left of something that was said, in ms.
pub const SHORTEST: u32 = 100;

// INVARIANT: speech lasts as long as it lasts, also where the recording plays faster. So its end on the clock of the
// recording is never set by hand.
fn end(map: &TimeMap, start: u32, long: u32) -> u32 {
    let last = map.clip_of(map.out_of(start) + long.max(1) - 1) + 1;
    match map.out_spans(start, last)[..] {
        [(a, b)] if (b - a).abs_diff(long) <= 2 => last,
        // It goes on in a part of the recording that lies elsewhere.
        _ => start + long,
    }
}

pub(crate) fn settle(doc: &mut EditDoc) {
    if !doc.sounds.iter().any(SoundItem::is_speech) {
        return;
    }
    let (map, dur) = (TimeMap::of(doc, doc.clip_ms), dur_bound(doc));
    for s in &mut doc.sounds {
        if let Some(own) = &s.speech {
            s.end_ms = end(&map, s.start_ms, own.long_ms()).min(dur);
        }
    }
}

fn fine(own: &Speech) -> bool {
    let inside = own.words.iter().all(|w| w.start_ms <= w.end_ms);
    let [from, to] = own.heard();
    plain_file(&own.file) && inside && from + SHORTEST <= to && to <= own.ms
}

pub(super) fn add(doc: &mut EditDoc, start_ms: u32, own: Speech) -> Option<SoundItem> {
    if !fine(&own) || start_ms >= dur_bound(doc) {
        return None;
    }
    let end_ms = start_ms + own.long_ms();
    let mut s = SoundItem::new(next_sound_id(doc), SPEECH.into(), start_ms, end_ms);
    let others = doc.sounds.iter().filter(|s| s.is_speech());
    let taken: Vec<(u32, u32, u32)> = others.map(|s| (s.start_ms, s.end_ms, s.layer)).collect();
    s.layer = auto_layer(&taken, start_ms, end_ms);
    s.speech = Some(Box::new(own));
    Some(s)
}

// Every moment of what was said that both have, in the old one and in the new one, from the first to the last.
fn both(old: &Speech, new: &Speech) -> Vec<(u32, u32)> {
    let was: Vec<_> = old.said().collect();
    let known = matched(&tokens(&new.of.say), &was);
    let mut out = vec![(0, 0)];
    let words = known.iter().zip(&new.words);
    out.extend(words.filter_map(|(t, w)| Some(((*t)?, w.start_ms))));
    out.push((old.long_ms(), new.long_ms()));
    out.dedup_by_key(|p| p.0);
    out
}

fn along(pairs: &[(u32, u32)], t: u32) -> u32 {
    let last = pairs[pairs.len() - 1];
    if t >= last.0 {
        return t - last.0 + last.1;
    }
    let i = pairs.partition_point(|p| p.0 <= t).max(1);
    let ((a, x), (b, y)) = (pairs[i - 1], pairs[i]);
    x + ((t - a) as u64 * y.saturating_sub(x) as u64 / (b - a) as u64) as u32
}

// INVARIANT: on a scene everything goes along with the words: what stood on one still does, and the scene and all
// after it get as much longer or shorter. A recording cannot wait, so there only what is said afterwards makes room.
fn again(doc: &mut EditDoc, i: usize, new: Speech) {
    let map = TimeMap::of(doc, doc.clip_ms);
    let s = &mut doc.sounds[i];
    let (start, id) = (s.start_ms, s.id.clone());
    let Some(old) = s.speech.replace(Box::new(new.clone())) else {
        return;
    };
    let last = end(&map, start, old.long_ms());
    let one = map.out_spans(start, last).len() == 1;
    if one && doc.clip_ms > 0 && start >= doc.clip_ms {
        let pairs = both(&old, &new);
        doc.moved(|t| match t.checked_sub(start) {
            Some(since) => start + along(&pairs, since),
            None => t,
        });
        return;
    }
    let mut free = end(&map, start, new.long_ms());
    let mut after: Vec<&mut SoundItem> = doc.sounds.iter_mut().collect();
    after.retain(|s| s.is_speech() && s.id != id && s.start_ms >= last);
    after.sort_by_key(|s| s.start_ms);
    for s in after {
        if s.start_ms >= free {
            break;
        }
        s.start_ms = free;
        let long = s.speech.as_deref().map_or(0, Speech::long_ms);
        free = end(&map, free, long);
    }
}

// INVARIANT: an end that is pulled leaves away what was said there. It never stretches what is left, and pulled back
// out it brings that back.
fn pull(doc: &mut EditDoc, i: usize, start: Option<u32>, stop: Option<u32>) {
    let (map, dur) = (TimeMap::of(doc, doc.clip_ms), dur_bound(doc));
    let s = &mut doc.sounds[i];
    let was = (s.start_ms, s.end_ms);
    let now = (
        start.unwrap_or(was.0).min(dur),
        stop.unwrap_or(was.1).min(dur),
    );
    let Some(own) = s.speech.as_deref_mut() else {
        return;
    };
    let ([from, to], film) = (own.heard(), |t: u32| map.out_of(t) as i64);
    let kept = if now.0 != was.0 && now.1 == was.1 {
        let by = film(now.0) - film(was.0);
        let first = (from as i64 + by).min(to as i64 - SHORTEST as i64).max(0);
        let went = film(was.0) + first - from as i64;
        s.start_ms = map.clip_of(went.max(0) as u32);
        [first as u32, to]
    } else if now.0 == was.0 && now.1 != was.1 {
        let long = film(now.1.max(1) - 1) + 1 - film(now.0);
        let last = (from as i64 + long)
            .max((from + SHORTEST) as i64)
            .min(own.ms as i64);
        [from, last as u32]
    } else {
        s.start_ms = now.0;
        [from, to]
    };
    own.part = Some(kept).filter(|p| *p != [0, own.ms]);
}

// The words of a block on the clock of the recording.
fn words(map: &TimeMap, s: &SoundItem) -> Vec<CaptionWord> {
    let from = map.out_of(s.start_ms);
    let on = |ms: u32| map.clip_of(from + ms);
    let all = s.speech.as_deref().map(|own| own.said());
    let all = all.into_iter().flatten().map(|w| CaptionWord {
        start_ms: on(w.start_ms),
        end_ms: on(w.end_ms),
        text: w.text,
    });
    all.filter(|w| w.start_ms < w.end_ms).collect()
}

fn over(c: &Caption, s: &SoundItem) -> bool {
    c.start_ms < s.end_ms && c.end_ms > s.start_ms
}

// Captions from what is said, in all blocks or in one, in the place of those that are there.
pub(super) fn caption(doc: &mut EditDoc, only: Option<&str>) {
    let map = TimeMap::of(doc, doc.clip_ms);
    let own = |s: &&SoundItem| s.is_speech() && !s.muted && only.is_none_or(|id| s.id == id);
    let blocks: Vec<SoundItem> = doc.sounds.iter().filter(own).cloned().collect();
    doc.captions.retain(|c| !blocks.iter().any(|s| over(c, s)));
    for s in &blocks {
        for c in group_words(&words(&map, s), &GroupLimits::default()) {
            let id = next_caption_id(doc);
            doc.captions.push(Caption { id, ..c });
        }
    }
    doc.captions.sort_by_key(|c| c.start_ms);
}

// Whether the captions over a block are the ones that were made from it.
fn captioned(doc: &EditDoc, s: &SoundItem) -> bool {
    let said = s.speech.as_deref().map(Speech::text).unwrap_or_default();
    let all = doc.captions.iter().filter(|c| over(c, s));
    let all: Vec<&str> = all.map(|c| c.text.as_str()).collect();
    !said.is_empty() && all.join(" ") == said
}

pub(super) fn change(doc: &mut EditDoc, id: &str, with: &mut SoundChange) {
    let spoken = |s: &SoundItem| s.id == id && s.is_speech();
    let Some(i) = doc.sounds.iter().position(spoken) else {
        return;
    };
    let new = with.speech.take().filter(|new| fine(new));
    let (start, stop) = (with.start_ms.take(), with.end_ms.take());
    if new.is_none() && start.is_none() && stop.is_none() {
        return;
    }
    let was = doc.sounds[i].clone();
    let captions = captioned(doc, &was);
    if captions {
        doc.captions.retain(|c| !over(c, &was));
    }
    if let Some(new) = new {
        again(doc, i, *new);
        settle(doc);
    }
    // A scene that got shorter may have taken blocks away.
    if let Some(i) = doc.sounds.iter().position(spoken) {
        pull(doc, i, start, stop);
        settle(doc);
    }
    if captions {
        caption(doc, Some(id));
    }
}

// Cuts something that was said in two, at a moment of the recording.
pub(super) fn split(doc: &mut EditDoc, id: &str, at_ms: u32) {
    let map = TimeMap::of(doc, doc.clip_ms);
    let next = next_sound_id(doc);
    let Some(i) = doc.sounds.iter().position(|s| s.id == id) else {
        return;
    };
    let s = &mut doc.sounds[i];
    let Some(own) = s.speech.as_deref_mut() else {
        return;
    };
    let ([from, to], since) = (
        own.heard(),
        map.out_of(at_ms).checked_sub(map.out_of(s.start_ms)),
    );
    let at = from + since.unwrap_or(0);
    if at < from + SHORTEST || at + SHORTEST > to {
        return;
    }
    let mut rest = own.clone();
    (own.part, rest.part) = (Some([from, at]), Some([at, to]));
    let rest = SoundItem {
        id: next,
        start_ms: at_ms,
        fade_in_ms: 0,
        speech: Some(Box::new(rest)),
        ..s.clone()
    };
    s.fade_out_ms = 0;
    doc.sounds.insert(i + 1, rest);
}

#[cfg(test)]
#[path = "speech_tests.rs"]
mod tests;
