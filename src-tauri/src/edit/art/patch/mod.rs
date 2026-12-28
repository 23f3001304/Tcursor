mod check;
mod focus;
mod tidy;
mod within;

use super::ready::graphics::ready;
use super::{svg, Art};
use crate::edit::words::patch::{lay, unknown};
use crate::shelf::begin;
use serde_json::{json, Value};
use std::sync::OnceLock;

fn full() -> &'static Value {
    static FULL: OnceLock<Value> = OnceLock::new();
    FULL.get_or_init(|| {
        serde_json::from_str(include_str!("full.json")).expect("the bundled example is valid")
    })
}

// What `like` and `svg` bring: whole drawings that the rest of the change is laid over.
fn begun(now: &Art, with: &Value) -> Result<Value, String> {
    let mut all = serde_json::to_value(now).map_err(|e| e.to_string())?;
    if let Some(key) = with.get("like").filter(|k| !k.is_null()) {
        let key = key.as_str().unwrap_or_default();
        let known = ready(key).map(|r| r.art.clone()).or_else(|| begin(key));
        all = known.ok_or_else(|| {
            let keys: Vec<&str> = super::ready::graphics::graphics()
                .iter()
                .map(|g| g.key.as_str())
                .collect();
            format!(
                "there is no graphic \"{key}\". There are {}",
                keys.join(", ")
            )
        })?;
        all["like"] = json!(key);
    }
    if let Some(text) = with.get("svg").and_then(Value::as_str) {
        let drawn = svg::read(text).map_err(|e| format!("\"svg\": {e}"))?;
        all["size"] = json!(drawn.size);
        all["parts"] = serde_json::to_value(drawn.parts).map_err(|e| e.to_string())?;
    }
    Ok(all)
}

// A drawing with a change laid over it. `parts` as a list takes the place of all parts; as an object it says
// for each id what is different about that part, `null` takes the part away, and a new id adds one. The error
// says what is wrong in words that a person or a model can act on.
pub fn patched(now: &Art, with: &Value) -> Result<Art, String> {
    if !with.is_object() {
        return Err("a graphic is an object, such as {\"parts\": [...]}".into());
    }
    // Colours and tables have the names that a drawing gives them.
    let mut plain = with.clone();
    if let Some(o) = plain.as_object_mut() {
        o.retain(|key, _| key != "tones" && key != "data");
    }
    if let Some(why) = unknown(&plain, full(), "") {
        return Err(why);
    }
    let old = begun(now, with)?;
    let mut all = old.clone();
    let mut change = with.clone();
    let parts = change.as_object_mut().and_then(|o| {
        o.remove("like");
        o.remove("svg");
        o.remove("parts")
    });
    lay(&mut all, &change);
    if let Some(parts) = parts {
        within::parts(&mut all, &parts)?;
    }
    let mut art: Art = serde_json::from_value(all.clone()).map_err(|e| check::faulty(&all, e))?;
    tidy::tidy(&mut art);
    if let Ok(old) = serde_json::from_value(old) {
        focus::forget(&mut art, &old);
    }
    check::check(&art)?;
    Ok(art)
}

#[cfg(test)]
#[path = "patch_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "inner_tests.rs"]
mod inner_tests;

#[cfg(test)]
#[path = "space_tests.rs"]
mod space_tests;
