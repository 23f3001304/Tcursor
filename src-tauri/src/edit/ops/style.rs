use crate::edit::model::EditDoc;
use serde_json::Value;

// The settings that make up how a video looks, with the user's word for each. INVARIANT: an edit reaches no
// other settings. Keys, sound, the AI and what the user has kept are not part of a video's look.
pub const PARTS: [(&str, &str); 7] = [
    ("background", "background"),
    ("appearance", "window"),
    ("cursor", "pointer"),
    ("clickfx", "clicks"),
    ("captions", "subtitles"),
    ("grade", "colours"),
    ("light", "brightness"),
];

// Objects are laid over each other key by key; anything else takes the place of what was there.
fn lay(over: &Value, on: &mut Value) {
    match (over.as_object(), on.as_object_mut()) {
        (Some(over), Some(on)) => {
            for (k, v) in over {
                lay(v, on.entry(k.clone()).or_insert(Value::Null));
            }
        }
        _ => *on = over.clone(),
    }
}

// `style` holds only what changes. What cannot be read leaves everything as it was.
pub fn set(doc: &mut EditDoc, style: &Value) {
    let Ok(mut all) = serde_json::to_value(&doc.settings) else {
        return;
    };
    for (part, _) in PARTS {
        if let Some(change) = style.get(part) {
            lay(change, &mut all[part]);
        }
    }
    if let Ok(settings) = serde_json::from_value(all) {
        doc.settings = settings;
    }
}

pub fn said(style: &Value) -> Vec<&'static str> {
    let has = |p: &&(&str, &str)| style.get(p.0).is_some();
    PARTS.iter().filter(has).map(|p| p.1).collect()
}

#[cfg(test)]
#[path = "style_tests.rs"]
mod tests;
