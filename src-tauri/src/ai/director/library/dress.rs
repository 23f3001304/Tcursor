use super::Entry;
use crate::edit::art::ready::styles::style;
use crate::edit::words::lay;
use serde_json::{json, Value};

// How wide the letters of a font run, next to the rounded one.
const WIDE: [(&str, f64); 6] = [
    ("rounded", 1.0),
    ("classic", 1.13),
    ("typewriter", 1.15),
    ("poster", 0.9),
    ("italic", 0.97),
    ("hand", 1.15),
];
// What the veil over a photo has in common with it.
const SAME: [&str; 12] = [
    "x", "y", "w", "h", "round", "turn", "scale", "about", "alpha", "data", "many", "come",
];

pub fn wide(art: &Value) -> f64 {
    let own = art["font"].as_str().unwrap_or_default();
    let font = match style(art["style"].as_str().unwrap_or("night")) {
        Some(s) if own.is_empty() => s.font.as_str(),
        _ => own,
    };
    WIDE.iter().find(|w| w.0 == font).map_or(1.0, |w| w.1)
}

// Makes the letters of a part smaller, whatever its size is written as.
fn smaller(p: &mut Value, by: f64) {
    let by = (by * 100.0).round() / 100.0;
    let size = match &p["size"] {
        Value::Number(n) => json!(n.as_f64().unwrap_or(0.0) * by),
        Value::String(s) => match s.rsplit_once(';') {
            Some((first, last)) => json!(format!("{first}; ({last}) * {by}")),
            None => json!(format!("({s}) * {by}")),
        },
        _ => return,
    };
    p["size"] = size;
}

// Letters that run wider than those a drawing was made with get smaller, so that every line keeps its length.
pub fn fitted(art: &mut Value, was: f64, now: f64) {
    if now <= was {
        return;
    }
    each_part(art, &mut |p| {
        if p["kind"] == "words" && p.get("font").is_none() {
            smaller(p, was / now);
        }
    });
}

// Puts other words into a headline. Longer ones get smaller, so that they take the same room: in a column that
// breaks its lines the longest word counts too.
pub fn said(head: &mut Value, text: &str) {
    let text = match head.get("star") {
        Some(_) => text.to_string(),
        None => text.replace('*', ""),
    };
    let long = |s: &str| s.chars().count().max(1) as f64;
    let word = |s: &str| s.split_whitespace().map(long).fold(1.0, f64::max);
    let was = head["text"].as_str().unwrap_or_default().to_string();
    let all = long(&was) / long(&text);
    let by = match head.get("w") {
        Some(_) => all.sqrt().min(word(&was) / word(&text)),
        None => all,
    };
    if by < 1.0 {
        smaller(head, by.max(0.3));
    }
    head["text"] = json!(text);
}

// Every part, also in groups and in drawings within the drawing that have no letters of their own.
fn each_part(of: &mut Value, act: &mut impl FnMut(&mut Value)) {
    let all = of.get_mut("parts").and_then(Value::as_array_mut);
    for p in all.into_iter().flatten() {
        act(p);
        each_part(p, act);
        let own = p.get_mut("art");
        if let Some(own) = own.filter(|a| a.get("style").is_none() && a.get("font").is_none()) {
            each_part(own, act);
        }
    }
}

// What lies over a photo: a screen, fog, scratches. It has the box of the photo and is cut there.
fn veiled(p: &Value, t: &Entry) -> Option<Value> {
    let id = p["id"].as_str().filter(|_| p["clip"] == true)?;
    let mut over = json!({"id": format!("{id}_veil"), "kind": "group", "clip": true});
    for key in SAME {
        if let Some(v) = p.get(key) {
            over[key] = v.clone();
        }
    }
    let own = t.veil.as_array()?.iter().cloned().map(|mut v| {
        v["id"] = json!(format!("{id}_{}", v["id"].as_str().unwrap_or_default()));
        v
    });
    over["parts"] = own.collect();
    Some(over)
}

fn photos(of: &mut Value, t: &Entry) {
    let Some(all) = of.get_mut("parts").and_then(Value::as_array_mut) else {
        return;
    };
    for mut p in std::mem::take(all) {
        photos(&mut p, t);
        if let Some(own) = p.get_mut("art") {
            photos(own, t);
        }
        let photo = p["kind"] == "picture";
        if photo && t.photo.is_object() {
            lay(&mut p, &t.photo);
        }
        let over = veiled(&p, t).filter(|_| photo);
        all.push(p);
        all.extend(over);
    }
}

// Puts a treatment on a drawing: colours and letters, what it does to photos, and what lies under and over all.
pub fn dressed(art: &mut Value, t: &Entry) {
    let was = wide(art);
    lay(art, t.art());
    let now = wide(art);
    fitted(art, was, now);
    photos(art, t);
    if let Some(all) = art["parts"].as_array_mut() {
        let own = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let on_it = std::mem::replace(all, own(&t.under));
        all.extend(on_it);
        all.extend(own(&t.top));
    }
}
