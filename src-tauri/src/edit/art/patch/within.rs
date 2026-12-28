use super::patched;
use crate::edit::art::Art;
use crate::edit::words::patch::{lay, unknown};
use crate::edit::words::place::Behind;
use serde_json::{json, Value};
use std::sync::OnceLock;

fn full() -> &'static Value {
    static FULL: OnceLock<Value> = OnceLock::new();
    FULL.get_or_init(|| {
        serde_json::from_str(include_str!("part.json")).expect("the bundled example is valid")
    })
}

fn known(part: &Value, way: &str) -> Result<(), String> {
    if !part.is_object() {
        return Err(format!("\"{way}\" has to be an object with a \"kind\""));
    }
    if let Some(why) = unknown(part, full(), &format!("{way}.")) {
        return Err(why);
    }
    for (i, p) in part["parts"].as_array().into_iter().flatten().enumerate() {
        known(p, &format!("{way}.parts[{i}]"))?;
    }
    Ok(())
}

// A drawing in a part is changed like any other. One that begins as a ready-made one lies on the ground and wears
// the colours of the drawing around it, unless it says that it has its own.
fn inner(part: &mut Value, change: &Value) -> Result<(), String> {
    let id = part["id"].as_str().unwrap_or("a part").to_string();
    let own = part.get("art").filter(|a| a.is_object()).cloned();
    let now: Art = own
        .map(serde_json::from_value)
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let mut art = patched(&now, change).map_err(|e| format!("in the graphic \"{id}\": {e}"))?;
    if change.get("like").is_some_and(|k| !k.is_null()) {
        let says = |key: &str| change.get(key).is_some();
        if !says("behind") {
            art.behind = Behind::default();
        }
        if !says("style") {
            art.style = String::new();
        }
    }
    part["art"] = serde_json::to_value(art).map_err(|e| e.to_string())?;
    Ok(())
}

fn inners(part: &mut Value) -> Result<(), String> {
    if let Some(art) = part.get("art").filter(|a| !a.is_null()).cloned() {
        part["art"] = Value::Null;
        inner(part, &art)?;
    }
    let all = part.get_mut("parts").and_then(Value::as_array_mut);
    all.into_iter().flatten().try_for_each(inners)
}

fn find<'a>(parts: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    for p in parts.as_array_mut()? {
        if p["id"] == id {
            return Some(p);
        }
        if let Some(inner) = p.get_mut("parts").and_then(|inner| find(inner, id)) {
            return Some(inner);
        }
    }
    None
}

fn without(parts: &mut Value, id: &str) -> bool {
    let Some(all) = parts.as_array_mut() else {
        return false;
    };
    let was = all.len();
    all.retain(|p| p["id"] != id);
    was != all.len()
        || all
            .iter_mut()
            .filter_map(|p| p.get_mut("parts"))
            .any(|inner| without(inner, id))
}

fn list(on: &mut Value) -> &mut Vec<Value> {
    if !on.is_array() {
        *on = json!([]);
    }
    on.as_array_mut().expect("it was just made a list")
}

fn ids(parts: &Value) -> Vec<&str> {
    let all = parts.as_array().into_iter().flatten();
    all.flat_map(|p| p["id"].as_str().into_iter().chain(ids(&p["parts"])))
        .collect()
}

// Puts a part into another group, on top of what is there. One that lies in it already stays where it is.
fn moved(on: &mut Value, id: &str, group: &str) -> Result<(), String> {
    let has = |g: &Value| {
        g["parts"]
            .as_array()
            .is_some_and(|all| all.iter().any(|p| p["id"] == id))
    };
    let g = find(on, group).ok_or(format!("there is no group \"{group}\""))?;
    if has(g) {
        return Ok(());
    }
    let part = find(on, id).cloned().unwrap_or_default();
    without(on, id);
    let g = find(on, group).ok_or(format!(
        "\"{id}\" cannot lie in \"{group}\", which is a part of it"
    ))?;
    list(&mut g["parts"]).push(part);
    Ok(())
}

fn one(on: &mut Value, id: &str, change: &Value) -> Result<(), String> {
    if change.is_null() {
        return match without(on, id) {
            true => Ok(()),
            false => Err(format!(
                "there is no part \"{id}\". There are {}",
                ids(on).join(", ")
            )),
        };
    }
    let mut own = change.clone();
    let taken = own
        .as_object_mut()
        .map(|o| ((o.remove("in"), o.remove("art")), o.remove("parts")));
    let ((into, art), all) =
        taken.ok_or_else(|| format!("\"parts.{id}\" has to be an object or null"))?;
    known(&own, &format!("parts.{id}"))?;
    if find(on, id).is_none() {
        if own.get("kind").is_none() {
            let all = ids(on).join(", ");
            return Err(format!(
                "there is no part \"{id}\". There are {all}. A new one needs \"kind\""
            ));
        }
        let into = into.as_ref().and_then(Value::as_str);
        let new = json!({ "id": id });
        match into {
            Some(group) => {
                let g = find(on, group).ok_or(format!("there is no group \"{group}\""))?;
                list(&mut g["parts"]).push(new);
            }
            None => list(on).push(new),
        }
    }
    if let Some(group) = into.as_ref().and_then(Value::as_str) {
        moved(on, id, group)?;
    }
    let part = find(on, id).expect("it is there or was just added");
    lay(part, &own);
    match art {
        Some(Value::Null) => part["art"] = Value::Null,
        Some(art) => inner(part, &art)?,
        None => {}
    }
    match all {
        Some(all) => parts(part, &all),
        None => Ok(()),
    }
}

// Lays a change of parts over those of a drawing or of a group.
pub fn parts(on: &mut Value, with: &Value) -> Result<(), String> {
    match with {
        Value::Array(all) => {
            for (i, p) in all.iter().enumerate() {
                known(p, &format!("parts[{i}]"))?;
            }
            let mut all = with.clone();
            all.as_array_mut()
                .into_iter()
                .flatten()
                .try_for_each(inners)?;
            on["parts"] = all;
            Ok(())
        }
        Value::Object(all) => {
            let own = &mut on["parts"];
            all.iter().try_for_each(|(id, change)| one(own, id, change))
        }
        Value::Null => {
            on["parts"] = json!([]);
            Ok(())
        }
        _ => Err("\"parts\" is a list of parts, or an object with a change for each id".into()),
    }
}
