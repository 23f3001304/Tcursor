use crate::edit::model::EditDoc;
use std::collections::HashSet;

pub(crate) fn next_zoom_id(doc: &EditDoc) -> String {
    let n = doc
        .zooms
        .iter()
        .filter_map(|z| z.id.strip_prefix('z').and_then(|s| s.parse::<u32>().ok()))
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.zooms.len() as u32);
    format!("z{}", n)
}

pub(crate) fn next_layout_id(doc: &EditDoc) -> String {
    let n = doc
        .layout
        .iter()
        .filter_map(|s| s.id.strip_prefix('l').and_then(|d| d.parse::<u32>().ok()))
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.layout.len() as u32);
    format!("l{}", n)
}

pub(crate) fn next_cam_id(doc: &EditDoc) -> String {
    let n = doc
        .camera_moves
        .iter()
        .filter_map(|m| m.id.strip_prefix('k').and_then(|d| d.parse::<u32>().ok()))
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.camera_moves.len() as u32);
    format!("k{}", n)
}

pub(crate) fn next_caption_id(doc: &EditDoc) -> String {
    let n = doc
        .captions
        .iter()
        .filter_map(|c| c.id.strip_prefix("cap").and_then(|d| d.parse::<u32>().ok()))
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.captions.len() as u32);
    format!("cap{}", n)
}

pub(crate) fn separate_caption_ids(doc: &mut EditDoc) {
    let mut taken: HashSet<String> = std::iter::empty()
        .chain(doc.zooms.iter().map(|x| &x.id))
        .chain(doc.layout.iter().map(|x| &x.id))
        .chain(doc.effects.iter().map(|x| &x.id))
        .chain(doc.looks.iter().map(|x| &x.id))
        .chain(doc.texts.iter().map(|x| &x.id))
        .chain(doc.camera_moves.iter().map(|x| &x.id))
        .chain(doc.speed.iter().map(|x| &x.id))
        .chain(doc.cuts.iter().map(|x| &x.id))
        .chain(doc.clips.iter().map(|x| &x.id))
        .chain(doc.sounds.iter().map(|x| &x.id))
        .cloned()
        .collect();
    for i in 0..doc.captions.len() {
        if !taken.insert(doc.captions[i].id.clone()) {
            let id = next_caption_id(doc);
            taken.insert(id.clone());
            doc.captions[i].id = id;
        }
    }
}

pub(crate) fn next_text_id(doc: &EditDoc) -> String {
    let n = doc
        .texts
        .iter()
        .filter_map(|t| t.id.strip_prefix('t').and_then(|d| d.parse::<u32>().ok()))
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.texts.len() as u32);
    format!("t{}", n)
}

pub(crate) fn next_look_id(doc: &EditDoc) -> String {
    let n = doc
        .looks
        .iter()
        .filter_map(|x| {
            x.id.strip_prefix("look")
                .and_then(|d| d.parse::<u32>().ok())
        })
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.looks.len() as u32);
    format!("look{}", n)
}

pub(crate) fn next_sound_id(doc: &EditDoc) -> String {
    let own = |id: &str| id.strip_prefix("snd").and_then(|d| d.parse::<u32>().ok());
    let last = doc.sounds.iter().filter_map(|x| own(&x.id)).max();
    format!("snd{}", last.map_or(0, |m| m + 1))
}

pub(crate) fn next_clip_id(doc: &EditDoc) -> String {
    let n = doc
        .clips
        .iter()
        .filter_map(|c| c.id.strip_prefix("cl").and_then(|d| d.parse::<u32>().ok()))
        .max()
        .map(|m| m + 1)
        .unwrap_or(doc.clips.len() as u32);
    format!("cl{}", n)
}

#[cfg(test)]
#[path = "ids_tests.rs"]
mod tests;
