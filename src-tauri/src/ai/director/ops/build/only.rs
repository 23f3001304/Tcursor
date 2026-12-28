use super::Args;
use crate::ai::director::ops::kinds::{may, must, Field, Kind};
use crate::edit::model::EditDoc;
use crate::edit::object::Only;
use crate::edit::ops::api::EditOp;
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
    let Some(only) = told(a, doc, dur_ms)? else {
        return Ok(());
    };
    for op in ops {
        if let EditOp::AddLook { with, .. } | EditOp::UpdateLook { with, .. } = op {
            with.only = Some(only.clone());
        }
    }
    Ok(())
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
