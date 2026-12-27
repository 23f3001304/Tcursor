use super::{check::check, recipes, tidy, Made};
use crate::edit::words::{lay, unknown};
use serde_json::{json, Value};
use std::sync::OnceLock;

// Every key there is, for saying which one of a change means nothing.
fn full() -> &'static Value {
    static FULL: OnceLock<Value> = OnceLock::new();
    FULL.get_or_init(|| {
        serde_json::from_str(include_str!("full.json")).expect("the bundled example is valid")
    })
}

// An effect with a change laid over it, every number in its bounds. Lists, the parts too, take the place of
// what was there. The error says what is wrong in words that a person or a model can act on.
pub fn patched(made: &Made, with: &Value) -> Result<Made, String> {
    if !with.is_object() {
        return Err(
            "an effect is an object, such as {\"name\": \"Glow\", \"parts\": [...]}.".into(),
        );
    }
    if let Some(why) = unknown(with, full(), "") {
        return Err(why);
    }
    // Another one to begin with takes the place of everything that was there.
    let like = with["like"]
        .as_str()
        .filter(|k| !k.is_empty() && *k != made.like);
    let made = match like {
        Some(key) => match recipes::named(key) {
            Some(r) => &r.made,
            None => return Err(format!("There is no ready-made effect \"{key}\".")),
        },
        None => made,
    };
    let mut all = serde_json::to_value(made).map_err(|e| e.to_string())?;
    lay(&mut all, with);
    match serde_json::from_value::<Made>(all.clone()) {
        Ok(m) => check(&m).map(|_| tidy(m)),
        Err(e) => {
            let alone =
                |key: &str| serde_json::from_value::<Made>(json!({ key: all[key] })).is_err();
            let at = with.as_object().and_then(|w| w.keys().find(|k| alone(k)));
            Err(at.map_or(e.to_string(), |key| format!("\"{key}\": {e}.")))
        }
    }
}
