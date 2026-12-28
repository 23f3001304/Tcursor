use super::{edit, known, newest, only, span, wire, Args, Ops, NEW};
use crate::edit::art::GRAPHIC;
use crate::edit::effect::STRENGTH_RANGE;
use crate::edit::look::LookValue;
use crate::edit::made::is_made;
use crate::edit::model::{EditDoc, EffectKind};
use crate::edit::ops::api::EditOp;
use crate::edit::ops::looks::LookChange;
use crate::edit::stand::{can_stand, stood, Stand};
use crate::edit::words::FREE_TEXT;
use crate::export::looks::catalog::{self, catalog, Entry, Kind, Need, Setting};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

type Set = BTreeMap<String, Option<LookValue>>;

fn entry(key: &str) -> Result<&'static Entry, String> {
    let all = catalog().looks.iter().map(|e| e.key.as_str());
    known(key, "effect", catalog::entry(key), all)
}

pub fn takes(s: &Setting) -> String {
    match s.kind {
        Kind::Pick => {
            let all: Vec<&str> = s.choices.iter().map(|c| c.key.as_str()).collect();
            format!("one of {}", all.join(", "))
        }
        Kind::Amount => "a number from 0 to 1".into(),
        Kind::Colour => "a colour such as \"#2f80ed\"".into(),
        Kind::Words => format!("words, at most {} letters", catalog::MAX_WORDS),
    }
}

fn settings(e: &Entry, a: &Args) -> Result<Option<Set>, String> {
    let Some(given) = a.get::<Map<String, Value>>("set") else {
        return Ok(None);
    };
    let mut out = Set::new();
    for (key, v) in given {
        let Some(s) = e.set.iter().find(|s| s.key == key) else {
            let keys: Vec<&str> = e.set.iter().map(|s| s.key.as_str()).collect();
            return Err(format!(
                "\"{}\" has no setting \"{key}\". It has {}",
                e.key,
                keys.join(", ")
            ));
        };
        let value: Option<LookValue> = serde_json::from_value(v)
            .map_err(|_| format!("the setting \"{key}\" must be {}", takes(s)))?;
        if value.as_ref().is_some_and(|v| !s.takes(v)) {
            return Err(format!("the setting \"{key}\" must be {}", takes(s)));
        }
        out.insert(key, value);
    }
    Ok(Some(out))
}

fn needed(e: &Entry, has: impl Fn(&str) -> bool) -> Result<(), String> {
    for n in &e.needs {
        let (key, say) = match n {
            Need::Rect => ("box", "the part of the screen it is about"),
            Need::Parts => ("parts", "the boxes on the screen it works with"),
            Need::Stills => ("moments", "the moments of the recording it shows"),
        };
        if !has(key) {
            return Err(format!("\"{}\" needs \"{key}\": {say}", e.key));
        }
    }
    Ok(())
}

fn stand(e: &Entry, a: &Args) -> Result<Option<Option<Value>>, String> {
    let Some(given) = a.get::<Value>("stand") else {
        return Ok(None);
    };
    if !can_stand(&e.key) {
        return Err(format!("\"{}\" has no words of its own to move", e.key));
    }
    stood(&Stand::default(), &given).map_err(|why| format!("\"stand\": {why}"))?;
    Ok(Some(Some(given)))
}

fn with(e: &Entry, a: &Args) -> Result<LookChange, String> {
    Ok(LookChange {
        whole: a.get("whole"),
        strength: a.num("strength"),
        set: settings(e, a)?,
        rect: a.get::<[f32; 4]>("box").map(Some),
        parts: a.get("parts"),
        stills: a.moments("moments"),
        stand: stand(e, a)?,
        layer: a.get("layer"),
        ..LookChange::default()
    })
}

fn whole_fits(e: &Entry, a: &Args) -> Result<bool, String> {
    let whole = a.get::<bool>("whole") == Some(true);
    if whole && !e.whole {
        return Err(format!(
            "\"{}\" is made for one moment, not for the whole video. Give \"from\" and \"to\", about {} s",
            e.key, e.secs
        ));
    }
    Ok(whole)
}

// The looks that hold a free text or a written effect have ops of their own.
fn listed(e: &Entry) -> Result<(), String> {
    match e.key.as_str() {
        FREE_TEXT => Err("free text is made with the op \"text\"".into()),
        GRAPHIC => Err("a graphic is made with the op \"graphic\"".into()),
        key if is_made(key) => Err("your own effects are made with the op \"effect\"".into()),
        _ => Ok(()),
    }
}

pub fn look(a: &Args) -> Ops {
    let e = entry(&a.text("look").unwrap_or_default())?;
    listed(e)?;
    let whole = whole_fits(e, a)?;
    needed(e, |k| a.has(k))?;
    let (start_ms, end_ms) = match span(a) {
        Ok(s) => s,
        Err(_) if whole => (0, 0),
        Err(e) => return Err(e),
    };
    Ok(vec![EditOp::AddLook {
        look: e.key.clone(),
        start_ms,
        end_ms,
        with: with(e, a)?,
    }])
}

pub fn look_change(a: &Args, id: &str, doc: &EditDoc) -> Result<EditOp, String> {
    let old = doc.looks.iter().find(|k| k.id == id).ok_or("it is gone")?;
    let e = entry(&a.text("look").unwrap_or(old.look.clone()))?;
    listed(e)?;
    whole_fits(e, a)?;
    needed(e, |k| {
        a.has(k)
            || match k {
                "box" => old.rect.is_some(),
                "parts" => !old.parts.is_empty(),
                _ => !old.stills.is_empty(),
            }
    })?;
    if a.get::<bool>("whole") == Some(false) && old.whole && span(a).is_err() {
        return Err("give \"from\" and \"to\" with \"whole\": false".into());
    }
    Ok(EditOp::UpdateLook {
        id: id.to_string(),
        with: LookChange {
            look: a.has("look").then(|| e.key.clone()),
            start_ms: a.ms("from"),
            end_ms: a.ms("to"),
            ..with(e, a)?
        },
    })
}

pub fn mix(a: &Args) -> Ops {
    let key = a.text("mix").unwrap_or_default();
    let all = catalog().mixes.iter().map(|m| m.key.as_str());
    let m = known(&key, "mix", catalog::mix(&key), all)?;
    let (start_ms, end_ms) = span(a)?;
    Ok(vec![EditOp::AddMix {
        mix: m.key.clone(),
        start_ms,
        end_ms,
    }])
}

pub fn mark(a: &Args, doc: &EditDoc) -> Ops {
    let (start_ms, end_ms) = span(a)?;
    let kind: EffectKind = a.get("kind").ok_or("it needs \"kind\"")?;
    fits(kind, a)?;
    if kind != EffectKind::Spotlight && !a.has("box") {
        return Err(format!(
            "{} needs \"box\"",
            wire(Some(kind)).unwrap_or_default()
        ));
    }
    let first = EditOp::AddEffect {
        kind,
        start_ms,
        end_ms,
        layer: a.get("layer"),
    };
    newest(marked(a, NEW, doc), first)
}

fn fits(kind: EffectKind, a: &Args) -> Result<(), String> {
    let hides = matches!(kind, EffectKind::Blur | EffectKind::Pixelate);
    if a.has("box") && kind == EffectKind::Spotlight {
        return Err("spotlight follows the pointer and takes no \"box\". Use highlight".into());
    }
    if a.has("object") && kind != EffectKind::Spotlight {
        return Err(
            "\"object\" is for spotlight. To blur an object use the look blur with \"only\"".into(),
        );
    }
    if a.has("strength") && !hides {
        return Err("\"strength\" is for blur and pixelate. Use \"dim\"".into());
    }
    if a.has("dim") && hides {
        return Err("\"dim\" is for spotlight and highlight. Use \"strength\"".into());
    }
    Ok(())
}

fn marked(a: &Args, id: &str, doc: &EditDoc) -> Result<EditOp, String> {
    let (lo, hi) = STRENGTH_RANGE;
    let mut v = json!({
        "op": "update_effect", "id": id, "rect": a.get::<[f32; 4]>("box"), "dim": a.num("dim"),
        "strength": a.num("strength").map(|s| lo + s * (hi - lo)),
    });
    if let (Some(v), Some(o)) = (v.as_object_mut(), only::lit(a, doc)?.as_object()) {
        v.extend(o.clone());
    }
    edit(v)
}

pub fn mark_change(a: &Args, id: &str, doc: &EditDoc) -> Result<EditOp, String> {
    let old = doc
        .effects
        .iter()
        .find(|e| e.id == id)
        .ok_or("it is gone")?;
    if a.has("kind") {
        return Err("the kind of a mark cannot change. Remove it and make a new one".into());
    }
    fits(old.kind, a)?;
    let mut v = serde_json::to_value(marked(a, id, doc)?).unwrap_or_default();
    v["start_ms"] = json!(a.ms("from"));
    v["end_ms"] = json!(a.ms("to"));
    v["layer"] = json!(a.get::<u32>("layer"));
    edit(v)
}
