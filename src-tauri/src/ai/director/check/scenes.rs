use super::during;
use crate::ai::director::draft::time::say;
use crate::edit::clip::Clip;
use crate::edit::model::EditDoc;

const GLIMPSE_MS: u32 = 250;

// The first stretch of a scene on which nothing stands. Only the ground of the video is seen there.
fn bare(doc: &EditDoc, c: &Clip) -> Option<(u32, u32)> {
    let looks = doc.looks.iter().filter(|k| !k.whole);
    let mut on: Vec<(u32, u32)> = looks.map(|k| (k.start_ms, k.end_ms)).collect();
    on.extend(doc.texts.iter().map(|t| (t.start_ms, t.end_ms)));
    on.sort_unstable();
    let mut at = c.src_in_ms;
    for (from, to) in on.into_iter().filter(|s| s.1 > c.src_in_ms) {
        if from > at + GLIMPSE_MS {
            break;
        }
        at = at.max(to);
    }
    let next = doc.looks.iter().filter(|k| !k.whole && k.start_ms > at);
    let end = next.map(|k| k.start_ms).fold(c.src_out_ms, u32::min);
    (end > at + GLIMPSE_MS).then_some((at, end))
}

pub fn empty(doc: &EditDoc) -> Vec<String> {
    let scenes = doc.clips.iter().filter(|c| doc.is_scene(c));
    let line = |c: &Clip| {
        let (from, to) = bare(doc, c)?;
        Some(format!(
            "Nothing stands on the scene {} {}, so only the ground is seen for {} s. Let its graphic last from {} to {}, or make the scene shorter.",
            c.id,
            during((from, to)),
            say(to - from),
            say(c.src_in_ms),
            say(c.src_out_ms)
        ))
    };
    scenes.filter_map(line).collect()
}

#[cfg(test)]
#[path = "scenes_tests.rs"]
mod tests;
