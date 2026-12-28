use super::{called, during, meet, of, place, Words};
use crate::ai::director::draft::blocks::{Block, BlockKind};
use crate::edit::captions::Caption;
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::export::looks::catalog::Place;
use crate::export::looks::plan::live::covers;

// So much may ask for the eye at one moment: say a zoom, a circle and a title.
const MOST_AT_ONCE: usize = 3;
const MOST_CHANGES: usize = 2;
const TOUCH_MS: u32 = 300;

fn span(k: &Look) -> (u32, u32) {
    if k.whole {
        (0, u32::MAX)
    } else {
        (k.start_ms, k.end_ms)
    }
}

fn blocks(looks: &[Look]) -> impl Iterator<Item = &Look> {
    looks.iter().filter(|k| !k.whole)
}

// One change-over shows at a time: the higher row, then the one that starts later. All other effects
// run together, also several of one place.
pub fn one_change(looks: &[Look]) -> Vec<String> {
    let cuts = blocks(looks).filter(|k| place(k) == Some(Place::Cut));
    let cuts: Vec<&Look> = cuts.collect();
    let mut out = Vec::new();
    for (i, a) in cuts.iter().enumerate() {
        for b in &cuts[i + 1..] {
            let Some(both) = meet(span(a), span(b)) else {
                continue;
            };
            let wins = if (a.layer, a.start_ms) > (b.layer, b.start_ms) {
                a
            } else {
                b
            };
            out.push(format!(
                "{} and {} both change the picture {}: only {} shows. Remove one or move it.",
                called(a),
                called(b),
                during(both),
                wins.id
            ));
        }
    }
    out
}

// Words have to be read from a picture that holds still.
pub fn moving_words(words: &[Words], looks: &[Look]) -> Vec<String> {
    let mut out = Vec::new();
    for w in words {
        for k in blocks(looks).filter(|k| k.id != w.id) {
            let moves = matches!(place(k), Some(Place::Depth | Place::Cut | Place::Click));
            let both = meet(w.span, span(k)).filter(|(a, b)| b - a > TOUCH_MS);
            if let (true, Some(both)) = (moves && w.count > 2, both) {
                out.push(format!(
                    "{} (\"{}\") has to be read while {} moves the picture {}. Let one go first.",
                    w.id,
                    w.first,
                    called(k),
                    during(both)
                ));
            }
        }
    }
    for (i, a) in words.iter().enumerate() {
        for b in &words[i + 1..] {
            if let Some(both) = meet(a.span, b.span).filter(|(s, e)| e - s > TOUCH_MS) {
                out.push(format!(
                    "{} and {} both have words to read {}. One after the other is easier.",
                    a.id,
                    b.id,
                    during(both)
                ));
            }
        }
    }
    out
}

// A drawing or a scene that fills the picture says it in its own words.
pub fn captioned(doc: &EditDoc) -> Vec<String> {
    let full = |k: &&Look| covers(k) || k.art.as_deref().is_some_and(|a| a.behind.hides());
    let over = |k: &Look| {
        let shared = |c: &Caption| meet((c.start_ms, c.end_ms), span(k));
        let mut all = doc.captions.iter().filter_map(shared);
        all.find(|(a, b)| b - a > TOUCH_MS)
    };
    let found = blocks(&doc.looks).filter(full);
    let found = found.filter_map(|k| over(k).map(|both| (k, both)));
    found
        .map(|(k, both)| {
            format!(
                "Captions lie over {} {}, which fills the picture. Take them out there, or keep them only because the user asked for subtitles.",
                called(k),
                during(both)
            )
        })
        .collect()
}

pub fn two_cameras(all: &[Block], looks: &[Look]) -> Vec<String> {
    let mut out = Vec::new();
    for z in of(all, BlockKind::Zoom) {
        for k in blocks(looks).filter(|k| place(k) == Some(Place::Depth)) {
            if let Some(both) = meet((z.from, z.to), span(k)) {
                out.push(format!(
                    "{} zooms while {} moves the window {}. Two cameras at once make people dizzy: keep one.",
                    z.id,
                    called(k),
                    during(both)
                ));
            }
        }
    }
    out
}

pub fn too_much(all: &[Block], looks: &[Look]) -> Vec<String> {
    let loud = |k: &&Look| !matches!(place(k), None | Some(Place::Light | Place::Blur));
    let mut spans: Vec<(u32, u32, &str)> = blocks(looks)
        .filter(loud)
        .map(|k| (k.start_ms, k.end_ms, k.id.as_str()))
        .collect();
    let others = all.iter().filter(|b| {
        matches!(b.kind, BlockKind::Zoom | BlockKind::Text)
            || (b.kind == BlockKind::Mark && !matches!(b.name.as_str(), "Blur" | "Pixelate"))
    });
    spans.extend(others.map(|b| (b.from, b.to, b.id.as_str())));
    spans.sort();
    let mut out: Vec<String> = Vec::new();
    let mut told_until = 0;
    for &(at, ..) in &spans {
        let now: Vec<&(u32, u32, &str)> = spans.iter().filter(|s| s.0 <= at && at < s.1).collect();
        if now.len() > MOST_AT_ONCE && at >= told_until {
            let ids: Vec<&str> = now.iter().map(|s| s.2).collect();
            let until = now.iter().map(|s| s.1).min().unwrap_or(at);
            out.push(format!(
                "{} things ask for attention at once {}: {}. One idea at a time.",
                now.len(),
                during((at, until)),
                ids.join(", ")
            ));
            told_until = until;
        }
    }
    out
}

pub fn many_changes(looks: &[Look]) -> Vec<String> {
    let mut kinds: Vec<&str> = blocks(looks)
        .filter(|k| place(k) == Some(Place::Cut))
        .map(|k| k.look.as_str())
        .collect();
    kinds.sort();
    kinds.dedup();
    if kinds.len() <= MOST_CHANGES {
        return Vec::new();
    }
    vec![format!(
        "There are {} different ways to change from one clip to the next: {}. Pick one and stay with it.",
        kinds.len(),
        kinds.join(", ")
    )]
}
