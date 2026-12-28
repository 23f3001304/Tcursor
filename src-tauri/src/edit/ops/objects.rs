use crate::edit::art::part::film::Film;
use crate::edit::model::EditDoc;
use crate::edit::object::{Kind, Object, Of};
use crate::edit::ops::api::EditOp;
use crate::edit::ops::region::dur_bound;
use crate::export::looks::plan::near::before;
use serde::{Deserialize, Serialize};

// What can be changed about an object. A field that is missing stays as it is.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct ObjectChange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<Of>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_ms: Option<u32>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::edit::ops::arrangement::double_option"
    )]
    pub rect: Option<Option<[f32; 4]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<[f32; 3]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u32>,
}

pub fn next_object_id(doc: &EditDoc) -> String {
    let own = |o: &Object| o.id.strip_prefix('o').and_then(|n| n.parse::<u32>().ok());
    let most = doc.objects.iter().filter_map(own).max().unwrap_or(0);
    format!("o{}", most + 1)
}

pub fn changed(o: Object, with: ObjectChange, all_ms: u32) -> Object {
    Object {
        id: o.id,
        name: with.name.filter(|n| !n.trim().is_empty()).unwrap_or(o.name),
        of: with.of.unwrap_or(o.of),
        kind: with.kind.unwrap_or(o.kind),
        at_ms: with.at_ms.unwrap_or(o.at_ms),
        rect: with.rect.unwrap_or(o.rect),
        points: with.points.unwrap_or(o.points),
        round: with.round.unwrap_or(o.round),
        start_ms: with.start_ms.unwrap_or(o.start_ms),
        end_ms: with.end_ms.unwrap_or(o.end_ms),
    }
    .tidy(all_ms)
}

// INVARIANT: an object is in the recording, so its time ends there and never reaches into a scene.
fn last_ms(doc: &EditDoc) -> u32 {
    match doc.clip_ms {
        0 => dur_bound(doc),
        ms => ms,
    }
}

pub fn apply_object(doc: &mut EditDoc, op: EditOp) {
    let all_ms = last_ms(doc);
    match op {
        EditOp::AddObject { with } => {
            let id = next_object_id(doc);
            let fresh = Object {
                name: format!("Object {}", &id[1..]),
                id,
                end_ms: all_ms,
                ..Object::default()
            };
            doc.objects.push(changed(fresh, with, all_ms));
        }
        EditOp::UpdateObject { id, with } => {
            if let Some(o) = doc.objects.iter_mut().find(|o| o.id == id) {
                *o = changed(o.clone(), with, all_ms);
            }
        }
        // INVARIANT: no effect is for an object that is gone. One that was works on everything again.
        EditOp::RemoveObject { id } => {
            doc.objects.retain(|o| o.id != id);
            for k in &mut doc.looks {
                k.only.take_if(|o| o.object == id);
                if let Some(art) = &mut k.art {
                    art.forget(&id);
                }
            }
            for e in &mut doc.effects {
                e.object.take_if(|o| *o == id);
            }
        }
        _ => {}
    }
}

// An object is there for as long as anything is for it, and a little longer, so that a block that is only moved a bit
// does not have it looked for again.
pub fn cover(doc: &mut EditDoc) {
    const SPARE_MS: u32 = 1000;
    if doc.objects.is_empty() {
        return;
    }
    let all_ms = last_ms(doc);
    let mut spans: Vec<(String, u32, u32)> = Vec::new();
    for k in &doc.looks {
        let on = match k.whole {
            true => (0, all_ms),
            false => (k.start_ms, k.end_ms),
        };
        let own = k.art.iter().flat_map(|a| a.cut_outs()).map(|c| (c, on));
        // What this one takes over from another graphic is still seen while it begins.
        let old = before(&doc.looks, k).and_then(|b| b.look.art.as_deref());
        let begins = (k.start_ms, k.start_ms.saturating_add(SPARE_MS));
        let old = old.into_iter().flat_map(|a| a.cut_outs());
        for ((film, id), on) in own.chain(old.map(|c| (c, begins))) {
            let at = match film {
                Film::Moment(ms) => (ms, ms),
                _ => on,
            };
            spans.push((id, at.0, at.1));
        }
        spans.extend(k.only.iter().map(|o| (o.object.clone(), on.0, on.1)));
    }
    let lights = doc.effects.iter();
    spans.extend(lights.filter_map(|e| Some((e.object.clone()?, e.start_ms, e.end_ms))));
    for (id, from, to) in spans {
        let to = to.min(all_ms);
        if from > to || from >= all_ms {
            continue;
        }
        let Some(o) = doc.objects.iter_mut().find(|o| o.id == id) else {
            continue;
        };
        if from < o.start_ms {
            o.start_ms = from.saturating_sub(SPARE_MS);
        }
        if to > o.end_ms {
            o.end_ms = to.saturating_add(SPARE_MS).min(all_ms);
        }
    }
}

#[cfg(test)]
#[path = "objects_tests.rs"]
mod tests;
