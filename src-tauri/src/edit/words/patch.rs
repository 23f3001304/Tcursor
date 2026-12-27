use super::recipes::{named, recipes, Recipe};
use super::{own, tidy, Words};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

// Every key there is, each with a value that is not its usual one.
fn full() -> &'static Value {
    static FULL: OnceLock<Value> = OnceLock::new();
    FULL.get_or_init(|| {
        let read = serde_json::from_str(include_str!("full.json"));
        let mut all: Value = read.expect("the bundled example is valid");
        all["steps"][0]["to"] = all["from"].clone();
        all["accent"]["stuff"] = all["ink"]["stuff"].clone();
        all
    })
}

// The first key that means nothing here, with its way there.
pub(crate) fn unknown(with: &Value, known: &Value, way: &str) -> Option<String> {
    match (with, known) {
        (Value::Object(w), Value::Object(k)) => w.iter().find_map(|(key, v)| {
            let way = format!("{way}{key}");
            match k.get(key).or(k.get("*")) {
                Some(of) => unknown(v, of, &format!("{way}.")),
                None => {
                    let keys: Vec<&str> = k.keys().map(String::as_str).collect();
                    Some(format!(
                        "\"{way}\" is not known. Here it can be: {}.",
                        keys.join(", ")
                    ))
                }
            }
        }),
        (Value::Array(w), Value::Array(k)) => {
            let of = k.first()?;
            w.iter().find_map(|v| unknown(v, of, way))
        }
        _ => None,
    }
}

// Lays `with` over `on`: parts of an object are laid over its parts, `null` takes a value away, and
// everything else, lists too, takes the place of what was there.
pub(crate) fn lay(on: &mut Value, with: &Value) {
    let Value::Object(w) = with else {
        *on = with.clone();
        return;
    };
    if !on.is_object() {
        *on = Value::Object(Map::new());
    }
    let Some(o) = on.as_object_mut() else { return };
    for (key, v) in w {
        if v.is_null() {
            o.remove(key);
        } else {
            lay(o.entry(key.clone()).or_insert(Value::Null), v);
        }
    }
}

fn recipe<'a>(all: &'a [Recipe], key: &Value, what: &str) -> Result<&'a Recipe, String> {
    let key = key.as_str().unwrap_or_default();
    named(all, key).ok_or_else(|| {
        let keys: Vec<&str> = all.iter().map(|r| r.key.as_str()).collect();
        format!(
            "There is no {what} \"{key}\". There are {}.",
            keys.join(", ")
        )
    })
}

// Lays a change over it. A ready-made texture that it names brings its formulas, and its colours too, which
// what the change itself says is laid over.
fn over(on: &mut Value, with: &Value) -> Result<(), String> {
    for of in ["ink", "accent"] {
        let look = &with[of]["stuff"]["look"];
        let Some(key) = look.as_str().filter(|k| !k.is_empty()) else {
            continue;
        };
        let r = recipe(&recipes().textures, &json!(key), "texture")?;
        lay(on, &json!({ of: { "stuff": null } }));
        lay(on, &json!({ of: r.words }));
        lay(on, &json!({ of: { "stuff": { "look": key } } }));
    }
    lay(on, with);
    Ok(())
}

fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        // Numbers have been through f32 on one side.
        (Some(a), Some(b)) => (a - b).abs() < 1e-4,
        _ => match (a.as_array(), b.as_array()) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
            _ => a == b,
        },
    }
}

// Takes away what a ready-made part brought, where nobody has changed it since.
fn without(on: &mut Value, brought: &Value) {
    let (Some(o), Some(b)) = (on.as_object_mut(), brought.as_object()) else {
        return;
    };
    for (key, v) in b {
        match o.get_mut(key) {
            Some(own) if own.is_object() && v.is_object() => without(own, v),
            Some(own) if same(own, v) => drop(o.remove(key)),
            _ => {}
        }
    }
}

// What the ready-made part of this kind that it has now brought to it.
fn brought(on: &Value, what: &str, all: &[Recipe]) -> Option<Value> {
    named(all, on[what].as_str()?).map(|r| r.words.clone())
}

// A ready-made style or movement takes the place of the one before it, and the rest of the change is laid
// over that. `like` starts from a whole ready-made text and nothing of the old one stays.
fn dress(on: &mut Value, with: &Value) -> Result<(), String> {
    let all = recipes();
    if let Some(key) = with.get("like") {
        let r = recipe(&all.texts, key, "text")?;
        *on = json!({});
        dress(on, &r.words)?;
        over(on, &r.words)?;
    }
    if let Some(key) = with.get("style").filter(|k| !k.is_null()) {
        let r = recipe(&all.styles, key, "style")?;
        if let Some(old) = brought(on, "style", &all.styles) {
            without(on, &old);
        }
        lay(on, &json!({"ink": null, "back": null, "accent": null}));
        over(on, &r.words)?;
    }
    if let Some(key) = with.get("motion").filter(|k| !k.is_null()) {
        let r = recipe(&all.motions, key, "motion")?;
        if let Some(old) = brought(on, "motion", &all.motions) {
            without(on, &old);
        }
        let old = json!({"show": null, "from": null, "steps": null, "waves": null, "play": null, "marks": null});
        lay(on, &old);
        over(on, &r.words)?;
    }
    Ok(())
}

// A free text with a change laid over it, every number in its bounds. The error says what is wrong in
// words that a person or a model can act on.
pub fn patched(words: &Words, with: &Value) -> Result<Words, String> {
    if !with.is_object() {
        return Err("a free text is an object, such as {\"text\": \"Hello\"}.".into());
    }
    let mut change = with.clone();
    change.as_object_mut().map(|o| o.remove("like"));
    if let Some(why) = unknown(&change, full(), "") {
        return Err(why);
    }
    let mut all = serde_json::to_value(words).map_err(|e| e.to_string())?;
    dress(&mut all, with)?;
    over(&mut all, &change)?;
    match serde_json::from_value::<Words>(all.clone()) {
        Ok(w) => own::check(&w).map(|_| tidy::tidy(w)),
        Err(e) => {
            let alone =
                |key: &str| serde_json::from_value::<Words>(json!({ key: all[key] })).is_err();
            let at = with.as_object().and_then(|w| w.keys().find(|k| alone(k)));
            Err(at.map_or(e.to_string(), |key| format!("\"{key}\": {e}.")))
        }
    }
}
