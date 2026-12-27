use super::{span, Args, Ops};
use crate::edit::look::LookValue;
use crate::edit::made::{self, recipes, Made, On};
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use crate::edit::ops::looks::LookChange;
use crate::edit::words::{self, Words, FREE_TEXT};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

fn object(a: &Args, key: &str) -> Option<Map<String, Value>> {
    a.get(key)
}

// INVARIANT: the edit drops a faulty change without a word, so everything is tried here first and the reason
// is given back.
fn tried(now: &Made, change: &Value) -> Result<Made, String> {
    made::patched(now, change).map_err(|e| format!("\"made\": {e}"))
}

fn spoken(now: &Words, change: &Value) -> Result<Words, String> {
    words::patched(now, change).map_err(|e| format!("\"words\": {e}"))
}

// The sliders of an effect, each checked against its own bounds.
fn sliders(
    m: Option<&Made>,
    a: &Args,
) -> Result<Option<BTreeMap<String, Option<LookValue>>>, String> {
    let Some(given) = object(a, "set") else {
        return Ok(None);
    };
    let knobs = m.map_or(&[][..], |m| &m.knobs);
    let mut out = BTreeMap::new();
    for (key, v) in given {
        let Some(k) = knobs.iter().find(|k| k.key == key) else {
            let all: Vec<&str> = knobs.iter().map(|k| k.key.as_str()).collect();
            return Err(match all.is_empty() {
                true => "this effect has no sliders to \"set\"".into(),
                false => format!("there is no slider \"{key}\". There are {}", all.join(", ")),
            });
        };
        let value = match v.as_f64().map(|v| v as f32) {
            None if v.is_null() => None,
            Some(v) if (k.from..=k.to).contains(&v) => Some(LookValue::Amount(v)),
            _ => return Err(format!("\"{key}\" goes from {} to {}", k.from, k.to)),
        };
        out.insert(key, value);
    }
    Ok(Some(out))
}

// How a text comes and goes when nothing is said about it.
fn dressed(with: &mut Map<String, Value>) {
    let moves = ["like", "motion", "from", "steps", "play", "show"];
    if !moves.iter().any(|k| with.contains_key(*k)) {
        with.insert("motion".into(), "line-up".into());
    }
}

fn on_letters(m: Option<&Made>) -> Result<(), String> {
    if m.is_some_and(|m| !m.on_words()) {
        return Err("\"made\" of a text works on its letters: a part needs \"words\": true, or sheets \"of\": \"words\". For the picture use the op effect".into());
    }
    Ok(())
}

pub fn text(a: &Args) -> Ops {
    let (start_ms, end_ms) = span(a)?;
    let mut with = object(a, "words").unwrap_or_default();
    let change = object(a, "made").map(Value::Object);
    let m = change
        .as_ref()
        .map(|c| tried(&Made::default(), c))
        .transpose()?;
    on_letters(m.as_ref())?;
    match m
        .as_ref()
        .and_then(|m| recipes::named(&m.like)?.words.clone())
    {
        // The letters an effect was drawn for, under what is wanted here.
        Some(own) => {
            let mut all = serde_json::to_value(own).unwrap_or_default();
            words::lay(&mut all, &Value::Object(with));
            with = all.as_object().cloned().unwrap_or_default();
        }
        None if m.is_none() => dressed(&mut with),
        None => {}
    }
    with.insert("text".into(), json!(a.text("text")));
    let with = Value::Object(with);
    spoken(&Words::default(), &with)?;
    Ok(vec![EditOp::AddLook {
        look: FREE_TEXT.into(),
        start_ms,
        end_ms,
        with: LookChange {
            set: sliders(m.as_ref(), a)?,
            words: Some(with),
            made: change,
            layer: a.get("layer"),
            ..LookChange::default()
        },
    }])
}

fn change_of(a: &Args) -> Option<Value> {
    let like = a.text("like").map(|k| json!(k));
    let mut made = object(a, "made");
    if let Some(k) = like {
        made.get_or_insert_default().insert("like".into(), k);
    }
    made.map(Value::Object)
}

fn whole_fits(m: &Made, whole: bool) -> Result<(), String> {
    if whole && m.on == On::Cut {
        return Err("an effect on a cut needs \"from\" and \"to\", about 0.4 to 0.9 s".into());
    }
    if m.on_words() {
        return Err("this one works on letters. Use the op text and give it as \"made\"".into());
    }
    Ok(())
}

pub fn effect(a: &Args) -> Ops {
    let change = change_of(a).ok_or("it needs \"like\" or \"made\"")?;
    let m = tried(&Made::default(), &change)?;
    let whole = a.get::<bool>("whole") == Some(true);
    whole_fits(&m, whole)?;
    let (start_ms, end_ms) = match span(a) {
        Ok(s) => s,
        Err(_) if whole => (0, 0),
        Err(e) => return Err(e),
    };
    Ok(vec![EditOp::AddLook {
        look: m.on.look().into(),
        start_ms,
        end_ms,
        with: with(a, Some(change), &m)?,
    }])
}

fn with(a: &Args, made: Option<Value>, m: &Made) -> Result<LookChange, String> {
    Ok(LookChange {
        whole: a.get("whole"),
        strength: a.num("strength"),
        set: sliders(Some(m), a)?,
        rect: a.get::<[f32; 4]>("box").map(Some),
        made,
        layer: a.get("layer"),
        ..LookChange::default()
    })
}

pub fn change(a: &Args, id: &str, doc: &EditDoc) -> Result<EditOp, String> {
    let old = doc.looks.iter().find(|k| k.id == id).ok_or("it is gone")?;
    let (start_ms, end_ms) = (a.ms("from"), a.ms("to"));
    let made = change_of(a);
    let now = old.made.as_deref().cloned();
    let m = match &made {
        Some(c) => Some(tried(&now.unwrap_or_default(), c)?),
        None => now,
    };
    let Some(w) = old.words.as_deref() else {
        let m = m.ok_or("it is gone")?;
        let whole = a.get("whole").unwrap_or(old.whole);
        whole_fits(&m, whole)?;
        if old.whole && !whole && span(a).is_err() {
            return Err("give \"from\" and \"to\" with \"whole\": false".into());
        }
        let with = LookChange {
            start_ms,
            end_ms,
            ..with(a, made, &m)?
        };
        return Ok(EditOp::UpdateLook {
            id: id.into(),
            with,
        });
    };
    on_letters(m.as_ref())?;
    let mut change = object(a, "words").unwrap_or_default();
    if let Some(text) = a.text("text") {
        change.insert("text".into(), text.into());
    } else if change.contains_key("like") {
        change.insert("text".into(), w.text.clone().into());
    }
    let change = Value::Object(change);
    spoken(w, &change)?;
    Ok(EditOp::UpdateLook {
        id: id.into(),
        with: LookChange {
            start_ms,
            end_ms,
            set: sliders(m.as_ref(), a)?,
            words: Some(change),
            made,
            layer: a.get("layer"),
            ..LookChange::default()
        },
    })
}

#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
