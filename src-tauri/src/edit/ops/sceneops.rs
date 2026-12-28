use crate::edit::clip::Clip;
use crate::edit::model::EditDoc;
use crate::edit::ops::clipops::split;
use crate::edit::ops::ids::next_clip_id;
use crate::edit::ops::region::dur_bound;

pub const SHORTEST: u32 = 200;
pub const LONGEST: u32 = 600_000;
// Nearer to the edge of a clip than this a scene goes beside it and does not split it.
const EDGE: u32 = 120;

// Where in the order a scene goes that was asked for at a moment of the recording.
fn place(doc: &mut EditDoc, at_ms: u32, full: u32) -> usize {
    let near = |c: &Clip| c.src_in_ms <= at_ms && at_ms <= c.src_out_ms;
    let Some(i) = doc.clips.iter().position(near) else {
        let first = doc.clips.iter().map(|c| c.src_in_ms).min();
        return if first.is_some_and(|f| at_ms < f) {
            0
        } else {
            doc.clips.len()
        };
    };
    let c = &doc.clips[i];
    if at_ms - c.src_in_ms < EDGE {
        return i;
    }
    if c.src_out_ms - at_ms >= EDGE {
        split(doc, at_ms, full);
    }
    i + 1
}

// Puts `ms` of empty film into the video, at a moment of the recording or at the end.
pub fn add(doc: &mut EditDoc, at_ms: Option<u32>, ms: u32) {
    if doc.clip_ms == 0 {
        return;
    }
    let ms = ms.clamp(SHORTEST, LONGEST);
    if doc.clips.is_empty() {
        let (src_in_ms, src_out_ms) = doc.trim.resolve(doc.clip_ms);
        doc.clips.push(Clip {
            id: next_clip_id(doc),
            src_in_ms,
            src_out_ms,
            transition_in_ms: 0,
        });
    }
    let full = dur_bound(doc);
    let i = at_ms.map_or(doc.clips.len(), |at| place(doc, at, full));
    let own = Clip {
        id: next_clip_id(doc),
        src_in_ms: full,
        src_out_ms: full + ms,
        transition_in_ms: 0,
    };
    doc.clips.insert(i, own);
}

// Sets how long a scene is. What stands behind it on the clock makes room, and what ended with it still does.
pub fn resize(doc: &mut EditDoc, id: &str, ms: u32) {
    let Some(c) = doc.clips.iter_mut().find(|c| c.id == id) else {
        return;
    };
    let (was, want) = (c.src_out_ms, c.src_in_ms + ms.clamp(SHORTEST, LONGEST));
    if want <= was {
        c.src_out_ms = want;
        return;
    }
    doc.moved(|t| if t >= was { t + (want - was) } else { t });
}

// A new start and end, for somebody who pulls at the edges of a scene. The start cannot go back into another scene.
pub fn reach(doc: &mut EditDoc, id: &str, start_ms: Option<u32>, end_ms: Option<u32>) {
    let Some(c) = doc.clips.iter().find(|c| c.id == id) else {
        return;
    };
    let (a, b) = (c.src_in_ms, c.src_out_ms);
    let before = doc.clips.iter().map(|c| c.src_out_ms).filter(|t| *t <= a);
    let lo = before.fold(doc.clip_ms, u32::max);
    let start = start_ms
        .unwrap_or(a)
        .clamp(lo, b.saturating_sub(SHORTEST).max(lo));
    let own = doc.clips.iter_mut().find(|c| c.id == id);
    own.expect("it was there").src_in_ms = start;
    resize(doc, id, end_ms.unwrap_or(b).saturating_sub(start));
}

// Takes a scene out with everything that stands on it.
pub fn remove(doc: &mut EditDoc, id: &str) {
    let Some(i) = doc.clips.iter().position(|c| c.id == id) else {
        return;
    };
    let gone = doc.clips.remove(i);
    let (a, b) = (gone.src_in_ms, gone.src_out_ms);
    if doc
        .clips
        .iter()
        .any(|c| c.src_in_ms < b && c.src_out_ms > a)
    {
        return;
    }
    doc.moved(|t| if t <= a { t } else { t.max(b) - (b - a) });
}
