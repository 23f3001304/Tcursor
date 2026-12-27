use crate::edit::look::{Look, LookValue, DEFAULT_STRENGTH, MAX_STILLS};
use crate::edit::made::{self, is_made, recipes, Made};
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use crate::edit::ops::effects::clamp_rect;
use crate::edit::ops::ids::next_look_id;
use crate::edit::ops::region::{auto_layer, clamp_order, dur_bound};
use crate::edit::stand::{can_stand, stood, Stand};
use crate::edit::words::{patched, Words, FREE_TEXT};
use crate::export::looks::catalog::{entry, mix, Place};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_PARTS: usize = 7;

// What can be changed about a look. A field that is missing stays as it is; a setting that is
// `null` goes back to the catalogue's value.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct LookChange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<BTreeMap<String, Option<LookValue>>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::edit::ops::arrangement::double_option"
    )]
    pub rect: Option<Option<[f32; 4]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<[f32; 4]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stills: Option<Vec<u32>>,
    // A change of a free text, laid over what is there: `null` puts a part back, a list replaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<serde_json::Value>,
    // The same for an effect that was written. `null` takes it off a free text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made: Option<serde_json::Value>,
    // Where the words of a ready-made look stand and how much of them is seen. `null` puts all of it back.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::edit::ops::arrangement::double_option"
    )]
    pub stand: Option<Option<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<u32>,
}

// The rows that are in use, by the older effects and by looks: both lie on the same track.
pub(crate) fn taken(doc: &EditDoc) -> Vec<(u32, u32, u32)> {
    let old = doc.effects.iter().map(|e| (e.start_ms, e.end_ms, e.layer));
    let new = doc.looks.iter().filter(|k| !k.whole);
    old.chain(new.map(|k| (k.start_ms, k.end_ms, k.layer)))
        .collect()
}

// The knobs of a written effect are settings too, each with bounds of its own.
fn knob(k: &Look, key: &str, v: &LookValue) -> bool {
    let knobs = k.made.iter().flat_map(|m| &m.knobs);
    matches!(v, LookValue::Amount(a) if a.is_finite()) && knobs.into_iter().any(|n| n.key == key)
}

fn keep_known(k: &mut Look) {
    let Some(e) = entry(&k.look) else { return };
    let mut set = std::mem::take(&mut k.set);
    set.retain(|key, v| e.set.iter().any(|s| s.key == *key && s.takes(v)) || knob(k, key, v));
    k.set = set;
}

// INVARIANT: a written effect lies where it says, so its look follows it. Every look of that kind has one.
fn write(k: &mut Look, with: Option<serde_json::Value>) {
    let free = k.look == FREE_TEXT;
    if with.as_ref().is_some_and(|w| w.is_null()) && free {
        k.made = None;
    } else if let Some(w) = with.filter(|w| !w.is_null()) {
        let now = k.made.as_deref().cloned().unwrap_or_default();
        if let Ok(next) = made::patched(&now, &w) {
            if next.on_words() && k.words.is_none() {
                let own = recipes::named(&next.like).and_then(|r| r.words.clone());
                k.words = Some(Box::new(own.unwrap_or_default()));
                k.look = FREE_TEXT.into();
            } else if !free {
                k.look = next.on.look().into();
            }
            k.made = Some(Box::new(next));
        }
    }
    if is_made(&k.look) && k.made.is_none() {
        k.made = Some(Box::new(Made::simple(&k.look)));
    }
    keep_known(k);
}

// What it says goes along when a text becomes another kind of text.
fn turn_into(k: &mut Look, key: String) {
    let said = match (&k.words, k.set.get("text")) {
        (Some(w), _) => Some(w.text.clone()),
        (None, Some(LookValue::Word(w))) => Some(w.clone()),
        _ => None,
    };
    k.look = key;
    let free = k.look == FREE_TEXT;
    if let Some(text) = said.filter(|t| !t.is_empty()) {
        if !free {
            k.set.insert("text".into(), LookValue::Word(text));
        } else if k.words.is_none() {
            k.words = Some(Box::new(Words {
                text,
                ..Words::default()
            }));
        }
    }
    k.words = k.words.take().filter(|_| free);
    k.made = k.made.take().filter(|_| free || is_made(&k.look));
    keep_known(k);
}

fn change(k: &mut Look, with: LookChange, dur: u32) {
    if let Some(key) = with.look.filter(|key| entry(key).is_some()) {
        turn_into(k, key);
    }
    if k.look == FREE_TEXT {
        let like = with.made.as_ref().and_then(|m| m["like"].as_str());
        let own = like.and_then(recipes::named).and_then(|r| r.words.clone());
        let now = k
            .words
            .take()
            .unwrap_or_else(|| Box::new(own.unwrap_or_default()));
        let next = with.words.and_then(|w| patched(&now, &w).ok());
        k.words = Some(next.map_or(now, Box::new));
    }
    write(k, with.made);
    if let Some(v) = with.start_ms {
        k.start_ms = v.min(dur);
    }
    if let Some(v) = with.end_ms {
        k.end_ms = v.min(dur);
    }
    clamp_order(&mut k.start_ms, &mut k.end_ms, with.start_ms.is_some());
    if let Some(v) = with.whole {
        k.whole = v;
    }
    if let Some(v) = with.strength.filter(|v| v.is_finite()) {
        k.strength = v.clamp(0.0, 1.0);
    }
    for (key, value) in with.set.into_iter().flatten() {
        let Some(s) = entry(&k.look).and_then(|e| e.set.iter().find(|s| s.key == key)) else {
            match value {
                Some(v) if knob(k, &key, &v) => drop(k.set.insert(key, v)),
                Some(_) => {}
                None => drop(k.set.remove(&key)),
            }
            continue;
        };
        match value {
            Some(v) if v == s.first => drop(k.set.remove(&key)),
            Some(v) if s.takes(&v) => drop(k.set.insert(key, v)),
            Some(_) => {}
            None => drop(k.set.remove(&key)),
        }
    }
    if let Some(r) = with.rect {
        k.rect = r.and_then(clamp_rect);
    }
    match with.stand.filter(|_| can_stand(&k.look)) {
        Some(Some(v)) => k.stand = stood(&k.stand, &v).unwrap_or(k.stand),
        Some(None) => k.stand = Stand::default(),
        None => {}
    }
    if let Some(p) = with.parts {
        k.parts = p.into_iter().filter_map(clamp_rect).collect();
        k.parts.truncate(MAX_PARTS);
    }
    if let Some(s) = with.stills {
        k.stills = s.into_iter().map(|t| t.min(dur)).collect();
        k.stills.truncate(MAX_STILLS);
    }
    if let Some(v) = with.layer {
        k.layer = v;
    }
}

fn add(doc: &mut EditDoc, look: String, start_ms: u32, end_ms: u32, with: LookChange) {
    if entry(&look).is_none() {
        return;
    }
    let dur = dur_bound(doc);
    let (start_ms, end_ms) = (start_ms.min(dur), end_ms.min(dur));
    let whole = with.whole == Some(true);
    if start_ms >= end_ms && !whole {
        return;
    }
    let layer = if whole {
        0
    } else {
        auto_layer(&taken(doc), start_ms, end_ms)
    };
    let mut k = Look {
        id: next_look_id(doc),
        look,
        start_ms,
        end_ms,
        whole,
        strength: DEFAULT_STRENGTH,
        set: BTreeMap::new(),
        rect: None,
        parts: Vec::new(),
        stills: Vec::new(),
        words: None,
        made: None,
        stand: Stand::default(),
        layer,
    };
    let with = LookChange {
        look: None,
        start_ms: None,
        end_ms: None,
        ..with
    };
    change(&mut k, with, dur);
    doc.looks.push(k);
}

fn add_mix(doc: &mut EditDoc, key: &str, start_ms: u32, end_ms: u32) {
    for part in mix(key).into_iter().flat_map(|m| &m.parts) {
        let Some(e) = entry(&part.look) else { continue };
        let natural = start_ms.saturating_add((e.secs * 1000.0) as u32);
        let end = if e.place == Place::Cut {
            natural.min(end_ms)
        } else {
            end_ms
        };
        let with = LookChange {
            strength: part.strength,
            set: Some(
                part.set
                    .iter()
                    .map(|(k, v)| (k.clone(), Some(v.clone())))
                    .collect(),
            ),
            ..LookChange::default()
        };
        add(doc, part.look.clone(), start_ms, end, with);
    }
}

pub fn apply_look(doc: &mut EditDoc, op: EditOp) {
    match op {
        EditOp::AddLook {
            look,
            start_ms,
            end_ms,
            with,
        } => add(doc, look, start_ms, end_ms, with),
        EditOp::UpdateLook { id, with } => {
            let dur = dur_bound(doc);
            if let Some(k) = doc.looks.iter_mut().find(|k| k.id == id) {
                change(k, with, dur);
            }
        }
        EditOp::RemoveLook { id } => doc.looks.retain(|k| k.id != id),
        EditOp::ClearLooks => doc.looks.clear(),
        EditOp::AddMix {
            mix,
            start_ms,
            end_ms,
        } => add_mix(doc, &mix, start_ms, end_ms),
        _ => {}
    }
}

#[cfg(test)]
#[path = "looks_tests.rs"]
mod tests;
