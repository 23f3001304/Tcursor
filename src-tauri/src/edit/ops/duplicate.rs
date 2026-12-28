use crate::edit::captions::{Caption, CaptionWord};
use crate::edit::look::Look;
use crate::edit::model::{CameraMove, EditDoc, EffectRegion, LayoutSeg, Speed, Zoom};
use crate::edit::ops::effects::next_effect_id;
use crate::edit::ops::ids::{
    next_cam_id, next_caption_id, next_layout_id, next_look_id, next_sound_id, next_text_id,
    next_zoom_id,
};
use crate::edit::ops::region::dur_bound;
use crate::edit::ops::timeops::next_speed_id;
use crate::edit::sound::SoundItem;
use crate::edit::text::TextItem;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CopyAt {
    pub id: String,
    pub start_ms: u32,
    #[serde(default)]
    pub layer: Option<u32>,
}

fn moved(from: (u32, u32), at: u32, dur: u32) -> Option<(u32, u32)> {
    let len = from.1.saturating_sub(from.0);
    let (s, e) = (at.min(dur), at.saturating_add(len).min(dur));
    (s < e).then_some((s, e))
}

fn moved_words(c: &Caption, start_ms: u32, end_ms: u32) -> Vec<CaptionWord> {
    let shift = |t: u32| (t as i64 + start_ms as i64 - c.start_ms as i64).max(0) as u32;
    c.words
        .iter()
        .filter(|w| shift(w.start_ms) < end_ms)
        .map(|w| CaptionWord {
            start_ms: shift(w.start_ms),
            end_ms: shift(w.end_ms).min(end_ms),
            text: w.text.clone(),
        })
        .collect()
}

pub fn duplicate(doc: &mut EditDoc, items: &[CopyAt]) {
    let src = doc.clone();
    let dur = dur_bound(doc);
    for item in items {
        copy_one(&src, doc, item, dur);
    }
    doc.captions.sort_by_key(|c| c.start_ms);
    doc.camera_moves.sort_by_key(|m| m.t_ms);
}

fn copy_one(src: &EditDoc, doc: &mut EditDoc, item: &CopyAt, dur: u32) {
    let at = |s: u32, e: u32| moved((s, e), item.start_ms, dur);
    let row = |own: u32| item.layer.unwrap_or(own);
    if let Some(z) = src.zooms.iter().find(|z| z.id == item.id) {
        if let Some((start_ms, end_ms)) = at(z.start_ms, z.end_ms) {
            doc.zooms.push(Zoom {
                id: next_zoom_id(doc),
                start_ms,
                end_ms,
                layer: row(z.layer),
                ..z.clone()
            });
        }
    } else if let Some(e) = src.effects.iter().find(|e| e.id == item.id) {
        if let Some((start_ms, end_ms)) = at(e.start_ms, e.end_ms) {
            doc.effects.push(EffectRegion {
                id: next_effect_id(doc),
                start_ms,
                end_ms,
                layer: row(e.layer),
                ..e.clone()
            });
        }
    } else if let Some(k) = src.looks.iter().find(|k| k.id == item.id) {
        if let Some((start_ms, end_ms)) = at(k.start_ms, k.end_ms) {
            doc.looks.push(Look {
                id: next_look_id(doc),
                start_ms,
                end_ms,
                layer: row(k.layer),
                ..k.clone()
            });
        }
    } else if let Some(s) = src.sounds.iter().find(|s| s.id == item.id) {
        if let Some((start_ms, end_ms)) = at(s.start_ms, s.end_ms) {
            doc.sounds.push(SoundItem {
                id: next_sound_id(doc),
                start_ms,
                end_ms,
                whole: false,
                layer: row(s.layer),
                ..s.clone()
            });
        }
    } else if let Some(t) = src.texts.iter().find(|t| t.id == item.id) {
        if let Some((start_ms, end_ms)) = at(t.start_ms, t.end_ms) {
            doc.texts.push(TextItem {
                id: next_text_id(doc),
                start_ms,
                end_ms,
                layer: row(t.layer),
                ..t.clone()
            });
        }
    } else if let Some(c) = src.captions.iter().find(|c| c.id == item.id) {
        if let Some((start_ms, end_ms)) = at(c.start_ms, c.end_ms) {
            doc.captions.push(Caption {
                id: next_caption_id(doc),
                start_ms,
                end_ms,
                text: c.text.clone(),
                words: moved_words(c, start_ms, end_ms),
            });
        }
    } else if let Some(l) = src.layout.iter().find(|l| l.id == item.id) {
        if let Some((start_ms, end_ms)) = at(l.start_ms, l.end_ms) {
            doc.layout.push(LayoutSeg {
                id: next_layout_id(doc),
                start_ms,
                end_ms,
                ..l.clone()
            });
        }
    } else if let Some(s) = src.speed.iter().find(|s| s.id == item.id) {
        if let Some((start_ms, end_ms)) = at(s.start_ms, s.end_ms) {
            doc.speed.push(Speed {
                id: next_speed_id(doc),
                start_ms,
                end_ms,
                factor: s.factor,
            });
        }
    } else if let Some(m) = src.camera_moves.iter().find(|m| m.id == item.id) {
        doc.camera_moves.push(CameraMove {
            id: next_cam_id(doc),
            t_ms: item.start_ms.min(dur),
            ..m.clone()
        });
    }
}

#[cfg(test)]
#[path = "duplicate_tests.rs"]
mod tests;
