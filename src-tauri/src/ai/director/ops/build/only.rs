use super::Args;
use crate::ai::director::draft::time::{say, say_span};
use crate::ai::director::ops::kinds::{may, must, Field, Kind};
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::edit::object::Only;
use crate::edit::ops::api::{apply, EditOp};
use crate::export::looks::plan::near;
use serde_json::json;

// The word that lets a block work on everything again.
const ALL: &str = "all";
const WIDE: f32 = 200.0;

pub static ONLY: &[Field] = &[
    must("object", Kind::Id, "Its id, from find_object or list_objects. \"all\" in a change: everything again."),
    may("rest", Kind::Flag, "true turns it round: everything but the object. Words and graphics then stand behind it."),
    may("soft", Kind::Num(0.0, WIDE), "How soft the change at its edge is, in pixels of a picture 1080 high. 0 is sharp, 4 to 12 is usual."),
    may("grow", Kind::Num(-WIDE, WIDE), "So many pixels more all around, or fewer."),
    may("reach", Kind::Num(0.0, 600.0), "With rest: only this near to the object, as for a glow or grain around it."),
];

pub fn known(doc: &EditDoc, id: &str) -> Result<(), String> {
    if doc.objects.iter().any(|o| o.id == id) {
        return Ok(());
    }
    let all: Vec<&str> = doc.objects.iter().map(|o| o.id.as_str()).collect();
    Err(match all.is_empty() {
        true => format!("There is no object \"{id}\". Find it with find_object first"),
        false => format!("There is no object \"{id}\". There are {}", all.join(", ")),
    })
}

fn told(a: &Args, doc: &EditDoc, dur_ms: u32) -> Result<Option<Option<Only>>, String> {
    let Some(o) = a.part("only", ONLY, dur_ms)? else {
        return Ok(None);
    };
    let id = o.text("object").ok_or("\"only\" needs \"object\"")?;
    if id == ALL {
        return Ok(Some(None));
    }
    known(doc, &id)?;
    let rest = o.get("rest").unwrap_or(false);
    if o.has("reach") && !rest {
        return Err("\"reach\" is how far around the object, so it needs \"rest\": true".into());
    }
    Ok(Some(Some(Only {
        object: id,
        rest,
        soft: o.num("soft").unwrap_or(0.0),
        grow: o.num("grow").unwrap_or(0.0),
        reach: o.num("reach").unwrap_or(0.0),
    })))
}

// Lays what a block is for over the edit that makes or changes it.
pub fn lay(ops: &mut [EditOp], a: &Args, doc: &EditDoc, dur_ms: u32) -> Result<(), String> {
    let only = told(a, doc, dur_ms)?;
    let mut looks = false;
    for op in &mut *ops {
        if let EditOp::AddLook { with, .. } | EditOp::UpdateLook { with, .. } = op {
            looks = true;
            with.only = only.clone().or(with.only.take());
        }
    }
    if !looks {
        return Ok(());
    }
    let (mut after, before) = (doc.clone(), broken(doc));
    ops.iter().cloned().for_each(|op| apply(&mut after, op));
    let mut new = broken(&after).into_iter().filter(|b| !before.contains(b));
    new.next().map_or(Ok(()), Err)
}

fn side(k: &Look) -> String {
    k.only.as_ref().map_or("without \"only\"".into(), |o| {
        let own = json!({ "object": o.object, "rest": o.rest });
        format!("with \"only\": {own}")
    })
}

// Blocks that would look broken although each of them could be made.
fn broken(doc: &EditDoc) -> Vec<String> {
    let in_scene = |k: &Look| doc.clip_ms > 0 && k.start_ms >= doc.clip_ms && !k.whole;
    let one = |k: &Look| {
        if k.only.is_some() && in_scene(k) {
            return Some(format!(
                "{} is in a scene, which shows nothing of the recording, so no object is there. Leave \"only\" out",
                say_span(k.start_ms, k.end_ms)
            ));
        }
        let was = near::before(&doc.looks, k)?.look;
        (side(was) != side(k)).then(|| {
            format!(
                "At {} s a part goes on from {} into the next graphic, and only one of the two is for an object, or each for another: the part would jump to the other side of it there. {} is {}, so make the other one like that too, or let the part come in another way than carry",
                say(k.start_ms),
                was.id,
                was.id,
                side(was)
            )
        })
    };
    doc.looks.iter().filter_map(one).collect()
}

// The object of a spotlight, as the edit takes it.
pub fn lit(a: &Args, doc: &EditDoc) -> Result<serde_json::Value, String> {
    let Some(id) = a.text("object") else {
        return Ok(json!({}));
    };
    if id == ALL {
        return Ok(json!({ "object": null }));
    }
    known(doc, &id)?;
    Ok(json!({ "object": id }))
}
