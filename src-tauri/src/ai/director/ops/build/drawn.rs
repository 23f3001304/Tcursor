use super::{only, span, Args, Ops};
use crate::edit::art::{self, Art, GRAPHIC};
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use crate::edit::ops::looks::LookChange;
use serde_json::{json, Map, Value};

// What an op says about the drawing: its `art`, and what it says to be `like`.
fn change_of(a: &Args) -> Option<Value> {
    let mut art: Option<Map<String, Value>> = a.get("art");
    if let Some(key) = a.text("like") {
        art.get_or_insert_default()
            .insert("like".into(), json!(key));
    }
    art.map(Value::Object)
}

// INVARIANT: the edit drops a faulty change without a word, so everything is tried here first and the reason
// is given back.
fn tried(now: &Art, change: &Value, doc: &EditDoc) -> Result<Art, String> {
    let art = art::patched(now, change).map_err(|e| format!("\"art\": {e}"))?;
    if art.parts.is_empty() {
        return Err("\"art\": it has no \"parts\", so nothing would be seen".into());
    }
    if let Some(id) = crate::shelf::missing(&art).first() {
        return Err(format!(
            "\"art\": there is no asset \"{id}\". list_assets names those there are"
        ));
    }
    for (_, object) in art.cut_outs() {
        only::known(doc, &object).map_err(|e| format!("\"art\": {e}"))?;
    }
    Ok(art)
}

pub fn graphic(a: &Args, doc: &EditDoc) -> Ops {
    let (start_ms, end_ms) = span(a)?;
    let change = change_of(a).ok_or("it needs \"like\" or \"art\"")?;
    let art = tried(&Art::default(), &change, doc)?;
    if art.say.trim().is_empty() {
        return Err(
            "\"art\": \"say\" is missing: a few words for what it shows, its name on the timeline"
                .into(),
        );
    }
    Ok(vec![EditOp::AddLook {
        look: GRAPHIC.into(),
        start_ms,
        end_ms,
        with: LookChange {
            art: Some(change),
            layer: a.get("layer"),
            ..LookChange::default()
        },
    }])
}

pub fn change(a: &Args, id: &str, doc: &EditDoc) -> Result<EditOp, String> {
    let old = doc.looks.iter().find(|k| k.id == id);
    let now = old.and_then(|k| k.art.as_deref()).ok_or("it is gone")?;
    let art = change_of(a);
    if let Some(c) = &art {
        tried(now, c, doc)?;
    }
    Ok(EditOp::UpdateLook {
        id: id.into(),
        with: LookChange {
            start_ms: a.ms("from"),
            end_ms: a.ms("to"),
            art,
            layer: a.get("layer"),
            ..LookChange::default()
        },
    })
}

#[cfg(test)]
#[path = "drawn_tests.rs"]
mod tests;
