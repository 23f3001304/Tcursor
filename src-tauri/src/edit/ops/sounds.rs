use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use crate::edit::ops::ids::next_sound_id;
use crate::edit::ops::region::{auto_layer, clamp_order, dur_bound};
use crate::edit::ops::speech;
use crate::edit::sound::{Music, SoundItem, MUSIC};
use crate::edit::speech::{Speech, SPEECH};
use crate::sound::{catalog, music::theory::Key};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Four times is 12 dB. Louder than that nothing is meant to be.
pub const MOST_GAIN: f32 = 4.0;
pub const MOST_PITCH: f32 = 24.0;
const MOST_MOMENTS: usize = 64;
const PACE: (f32, f32) = (50.0, 200.0);

// What can be changed about a sound. A field that is missing stays as it is.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct SoundChange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fade_in_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fade_out_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<u32>,
    // Laid over the music that is there: `null` lets the style choose that part again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub music: Option<Value>,
    // Something that was said, or what is said instead now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speech: Option<Box<Speech>>,
}

fn number(v: f32, (lo, hi): (f32, f32)) -> Option<f32> {
    v.is_finite().then(|| v.clamp(lo, hi))
}

fn known(m: &Music) -> bool {
    catalog::style(&m.style).is_some() && m.key.as_deref().is_none_or(|k| Key::read(k).is_some())
}

// Music with a change laid over it, or as it was when the change makes no sense.
fn rewritten(now: &Music, with: &Value) -> Music {
    let Ok(mut all) = serde_json::to_value(now) else {
        return now.clone();
    };
    for (key, v) in with.as_object().into_iter().flatten() {
        match v {
            Value::Null => drop(all.as_object_mut().map(|a| a.remove(key))),
            v => all[key] = v.clone(),
        }
    }
    let next = serde_json::from_value::<Music>(all).ok().filter(known);
    let mut m = next.unwrap_or_else(|| now.clone());
    m.bpm = m.bpm.and_then(|b| number(b, PACE));
    m.energy.retain(|v| v.is_finite());
    m.energy.iter_mut().for_each(|v| *v = v.clamp(0.0, 1.0));
    m.energy.truncate(MOST_MOMENTS);
    m.parts.sort_by_key(|p| p.at_ms);
    m.parts.truncate(MOST_MOMENTS);
    m.hits.sort_unstable();
    m.hits.dedup();
    m.hits.truncate(MOST_MOMENTS);
    m
}

// INVARIANT: the block of an effect is as long as the effect can be. The end that was not moved stays.
fn fit_length(s: &mut SoundItem, was: (u32, u32), dur: u32) {
    let Some(e) = catalog::effect(&s.kind) else {
        return;
    };
    let ms = |secs: f32| (secs * 1000.0).round() as u32;
    let len = s.end_ms.saturating_sub(s.start_ms);
    let len = len.clamp(ms(e.least), ms(e.most));
    if s.end_ms == was.1 && s.start_ms != was.0 {
        s.start_ms = s.end_ms.saturating_sub(len);
    } else {
        s.end_ms = (s.start_ms + len).min(dur);
    }
}

fn change(s: &mut SoundItem, with: SoundChange, dur: u32) {
    let was = (s.start_ms, s.end_ms);
    // INVARIANT: only an effect can become another one. Music and speech lie on tracks of their own.
    let effect = |k: &str| catalog::effect(k).is_some();
    let kind = with.kind.filter(|k| effect(&s.kind) && effect(k));
    s.kind = kind.unwrap_or_else(|| s.kind.clone());
    if let Some(v) = with.start_ms {
        s.start_ms = v.min(dur);
    }
    if let Some(v) = with.end_ms {
        s.end_ms = v.min(dur);
    }
    clamp_order(&mut s.start_ms, &mut s.end_ms, with.start_ms.is_some());
    fit_length(s, was, dur);
    s.gain = with
        .gain
        .and_then(|v| number(v, (0.0, MOST_GAIN)))
        .unwrap_or(s.gain);
    s.fade_in_ms = with.fade_in_ms.unwrap_or(s.fade_in_ms);
    s.fade_out_ms = with.fade_out_ms.unwrap_or(s.fade_out_ms);
    s.muted = with.muted.unwrap_or(s.muted);
    s.take = with.take.unwrap_or(s.take);
    s.layer = with.layer.unwrap_or(s.layer);
    if s.is_music() {
        s.whole = with.whole.unwrap_or(s.whole);
        if let (Some(m), Some(w)) = (&mut s.music, with.music) {
            **m = rewritten(m, &w);
        }
    } else {
        let pitch = with
            .pitch
            .and_then(|v| number(v, (-MOST_PITCH, MOST_PITCH)));
        s.pitch = pitch.unwrap_or(s.pitch);
        s.strength = with
            .strength
            .and_then(|v| number(v, (0.0, 1.0)))
            .unwrap_or(s.strength);
    }
}

fn without_place(with: SoundChange) -> SoundChange {
    SoundChange {
        kind: None,
        start_ms: None,
        end_ms: None,
        ..with
    }
}

fn taken(doc: &EditDoc, music: bool) -> Vec<(u32, u32, u32)> {
    let all = doc.sounds.iter().filter(|s| !s.whole && !s.is_speech());
    let same = all.filter(|s| s.is_music() == music);
    same.map(|s| (s.start_ms, s.end_ms, s.layer)).collect()
}

fn add(doc: &mut EditDoc, kind: String, start_ms: u32, end_ms: u32, mut with: SoundChange) {
    let dur = dur_bound(doc);
    if kind == SPEECH {
        let own = with.speech.take();
        if let Some(mut s) = own.and_then(|own| speech::add(doc, start_ms, *own)) {
            let place = (s.start_ms, s.end_ms);
            change(&mut s, without_place(with), dur);
            (s.start_ms, s.end_ms) = place;
            doc.sounds.push(s);
        }
        return;
    }
    let music = kind == MUSIC;
    let mut own = None;
    if music {
        let style = with.music.as_ref().and_then(|m| m["style"].as_str());
        let Some(style) = style.and_then(catalog::style) else {
            return;
        };
        own = Some(Box::new(Music {
            style: style.key.clone(),
            ..Music::default()
        }));
    } else if catalog::effect(&kind).is_none() {
        return;
    }
    let (start_ms, end_ms) = (start_ms.min(dur), end_ms.min(dur));
    if start_ms >= end_ms && with.whole != Some(true) {
        return;
    }
    let mut s = SoundItem::new(next_sound_id(doc), kind, start_ms, end_ms);
    s.music = own;
    s.layer = auto_layer(&taken(doc, music), start_ms, end_ms);
    change(&mut s, without_place(with), dur);
    doc.sounds.push(s);
}

pub fn apply_sound(doc: &mut EditDoc, op: EditOp) {
    match op {
        EditOp::AddSound {
            kind,
            start_ms,
            end_ms,
            with,
        } => add(doc, kind, start_ms, end_ms, with),
        EditOp::UpdateSound { id, mut with } => {
            speech::change(doc, &id, &mut with);
            let dur = dur_bound(doc);
            if let Some(s) = doc.sounds.iter_mut().find(|s| s.id == id) {
                change(s, with, dur);
            }
        }
        EditOp::SplitSpeech { id, at_ms } => speech::split(doc, &id, at_ms),
        EditOp::CaptionSpeech => speech::caption(doc, None),
        EditOp::RemoveSound { id } => doc.sounds.retain(|s| s.id != id),
        EditOp::ClearSounds => doc.sounds.clear(),
        _ => {}
    }
}

#[cfg(test)]
#[path = "sounds_tests.rs"]
mod tests;
