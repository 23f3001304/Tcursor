use super::dress::{dressed, fitted, said, wide};
use super::{library, Entry, Sort, Takes};
use crate::edit::words::lay;
use serde_json::{json, Value};

// The place of a layout that a form goes into, and the headline that both have.
const MAIN: &str = "main";
const HEAD: &str = "head";

// Of the drawing or of its groups. What lies in a drawing within it is not its own.
fn part<'a>(of: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    let all = of.get_mut("parts")?.as_array_mut()?;
    if let Some(i) = all.iter().position(|p| p["id"] == id) {
        return all.get_mut(i);
    }
    all.iter_mut().find_map(|p| part(p, id))
}

fn without(of: &mut Value, id: &str) {
    let all = of.get_mut("parts").and_then(Value::as_array_mut);
    if let Some(all) = all {
        all.retain(|p| p["id"] != id);
        all.iter_mut().for_each(|p| without(p, id));
    }
}

// Whether a form can stand in the main place of a layout, and if not, what can.
fn fits(form: &Entry, layout: &Entry) -> Result<(), String> {
    let key = &layout.key;
    match layout.takes {
        Takes::Photo => Err(format!(
            "\"{key}\" has a photo in its main place and not a form. Take another layout, such as two-thirds"
        )),
        Takes::Flat if !form.flat => {
            let flat = library().iter().filter(|e| e.flat).map(|e| e.key.as_str());
            Err(format!(
                "The main place of \"{key}\" is a low strip. It takes a photo, or a form that may be low: {}",
                flat.collect::<Vec<_>>().join(", ")
            ))
        }
        _ => Ok(()),
    }
}

// The form without what the layout says for it: its ground, its colours, its camera and its headline, which
// goes up into the layout. It keeps its headline if that is the picture itself, or if the one of the layout would
// lie on it.
fn inner(form: &Entry, layout: &Entry, all: &mut Value) -> Value {
    let mut art = form.art().clone();
    let own = part(&mut art, HEAD).map(|h| h["text"].as_str().unwrap_or_default().to_string());
    if layout.takes == Takes::Own {
        without(all, HEAD);
    } else if let (Some(text), Some(head), false) = (own, part(all, HEAD), form.keeps) {
        said(head, &text);
        without(&mut art, HEAD);
        for (name, v) in &form.room {
            art["beats"][name] = v.clone();
        }
    }
    let was = wide(&art);
    for key in ["say", "style", "tones", "behind", "view"] {
        art.as_object_mut().map(|o| o.remove(key));
    }
    if layout.panel {
        art["behind"] = json!({"tone": "ground", "much": 1});
    }
    if art.get("font").is_none() {
        fitted(&mut art, was, wide(layout.art()));
    }
    art
}

fn filled(layout: &Entry, form: &Entry) -> Value {
    let mut all = layout.art().clone();
    let own = inner(form, layout, &mut all);
    all["say"] = form.art()["say"].clone();
    if let Some(main) = part(&mut all, MAIN) {
        let mut place = json!({"id": MAIN, "kind": "graphic", "clip": true});
        for key in ["x", "y", "w", "h", "come"] {
            if let Some(v) = main.get(key) {
                place[key] = v.clone();
            }
        }
        place["art"] = own;
        *main = place;
    }
    all
}

// A change of a drawing laid over it, part by part. What it says of a part that is not there is left out.
fn over(art: &mut Value, change: &Value) {
    if !change.is_object() {
        return;
    }
    let mut change = change.clone();
    let parts = change.as_object_mut().and_then(|o| o.remove("parts"));
    lay(art, &change);
    for (id, own) in parts.iter().filter_map(Value::as_object).flatten() {
        if let Some(p) = part(art, id) {
            lay(p, own);
        }
    }
}

// The parts come one after the other, all in the way of the movement. `step` is the time between two of them,
// and several ways take turns.
fn dealt(art: &mut Value, each: &Value) {
    let step = each["step"].as_f64().unwrap_or(0.0);
    let first = each["at"].as_f64().unwrap_or(0.0);
    let ways = each["how"].as_array();
    for (i, p) in art["parts"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let mut come = each.clone();
        come["at"] = json!(((first + step * i as f64) * 100.0).round() / 100.0);
        if let Some(all) = ways.filter(|all| !all.is_empty()) {
            come["how"] = all[i % all.len()].clone();
        }
        come.as_object_mut().map(|o| o.remove("step"));
        lay(p, &json!({"come": come}));
    }
}

// A camera looks at the headline and at the main thing. Without a layout the main thing is what a form carries on,
// and where one of them is missing it sees the whole page.
fn aimed(art: &mut Value, form: Option<&&Entry>) {
    let mut stops = art["view"].take();
    for stop in stops.as_array_mut().into_iter().flatten() {
        let Some(to) = stop["to"].as_str().map(str::to_string) else {
            continue;
        };
        let carried = form.filter(|_| to == MAIN).map(|f| f.carry.clone());
        let there = [Some(to), carried]
            .into_iter()
            .flatten()
            .find(|id| part(art, id).is_some());
        lay(stop, &json!({"to": there}));
    }
    art["view"] = stops;
}

// A form, a layout, a treatment and a movement as one drawing, any of them left out but the first two.
pub fn mixed(of: &[&Entry]) -> Result<Value, String> {
    let one = |sort: Sort| {
        let mut all = of.iter().filter(|e| e.kind == sort);
        match (all.next(), all.next()) {
            (Some(a), Some(b)) => Err(format!(
                "\"{}\" and \"{}\" are both a {}. Take one of them",
                a.key,
                b.key,
                sort.name()
            )),
            (a, _) => Ok(a),
        }
    };
    let (form, layout) = (one(Sort::Form)?, one(Sort::Layout)?);
    let mut art = match (form, layout) {
        (Some(f), Some(l)) => {
            fits(f, l)?;
            filled(l, f)
        }
        (Some(e), None) | (None, Some(e)) => e.art().clone(),
        (None, None) => return Err("a mix begins with a form or a layout".into()),
    };
    if let Some(m) = one(Sort::Movement)? {
        if m.is_whole() {
            return Err(format!(
                "\"{}\" is a picture of its own that shows the movement. Get it alone and build yours like it",
                m.key
            ));
        }
        over(&mut art, m.art());
        if m.each.is_object() {
            dealt(&mut art, &m.each);
        }
        if m.art()["view"].is_array() {
            aimed(&mut art, form);
        }
    }
    if let Some(t) = one(Sort::Treatment)? {
        dressed(&mut art, t);
    }
    Ok(art)
}
