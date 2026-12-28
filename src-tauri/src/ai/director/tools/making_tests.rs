use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use crate::make::fake::Place;
use crate::make::packs::PICTURES;
use crate::make::watch::Now;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

fn ask(w: &mut Workspace, name: &str, given: Value) -> Reply {
    run(tool(name).unwrap(), w, &given)
}

#[test]
fn it_says_that_it_is_not_set_up_and_fetches_nothing() {
    let (mut w, _) = workspace();
    let mug = json!({"say": "a mug", "kind": "object"});
    let r = ask(&mut w, "make_picture", mug.clone());
    assert!(r.error && r.text.contains("Only the user"), "{}", r.text);
    let p = Place::new("ai-not-set-up");
    w.making.bench = Some(p.0.clone());
    let r = ask(&mut w, "make_picture", mug);
    assert!(
        r.error && r.text.contains("Settings, under Pictures and voices"),
        "{}",
        r.text
    );
    let r = ask(&mut w, "make_model", json!({"say": "a mug"}));
    assert!(r.error && r.text.contains("not switched on"), "{}", r.text);
    assert!(!p.0.folder().exists());
}

#[test]
fn a_picture_is_made_shown_and_can_be_used_by_its_id() {
    let (mut w, _) = workspace();
    let p = Place::new("ai-picture").with(&PICTURES);
    let told: Arc<Mutex<Vec<Now>>> = Arc::default();
    let seen = told.clone();
    w.making = Making {
        bench: Some(p.0.clone()),
        watch: Watch::new(move |n| seen.lock().unwrap().push(n), Arc::default()),
        ..Making::default()
    };
    let given =
        json!({"say": "one red ring", "kind": "object", "shape": "square", "seed": 920_001});
    let r = ask(&mut w, "make_picture", given);
    assert!(!r.error, "{}", r.text);
    assert_eq!(r.pictures.len(), 1);
    assert!(told.lock().unwrap().iter().any(|n| n.line == "Painting"));
    let id = r
        .text
        .split(' ')
        .find(|s| s.starts_with("one-red-ring-"))
        .unwrap();
    let id = id.trim_end_matches(':').to_string();
    let r = ask(&mut w, "list_assets", json!({"id": id}));
    assert!(
        r.text.contains("\"one red ring\"") && r.text.contains("920001"),
        "{}",
        r.text
    );
    let said = ask(
        &mut w,
        "make_picture",
        json!({"say": "x", "kind": "poster"}),
    );
    assert!(
        said.error && said.text.contains("one of object"),
        "{}",
        said.text
    );
    let given = json!({"say": "a ring", "kind": "object", "like": ["gone-1"]});
    assert!(ask(&mut w, "make_picture", given)
        .text
        .contains("no asset \"gone-1\""));

    w.making.count = MOST;
    let r = ask(
        &mut w,
        "make_picture",
        json!({"say": "a ring", "kind": "object"}),
    );
    assert!(r.error && r.text.contains("12 already"));
}

#[test]
fn a_photo_is_taken_apart_into_two_that_fit_on_each_other() {
    let (mut w, _) = workspace();
    let p = Place::new("ai-split").with(&PICTURES);
    w.making.bench = Some(p.0.clone());
    let given = json!({"say": "one red ring on a wall", "kind": "photo", "seed": 920_003});
    let r = ask(&mut w, "make_picture", given);
    let id = r.text.split(' ').find(|s| s.starts_with("one-red-ring-"));
    let id = id.unwrap().trim_end_matches(':').to_string();
    let r = ask(
        &mut w,
        "split_picture",
        json!({"id": id, "front": "the red ring"}),
    );
    assert!(!r.error, "{}", r.text);
    assert_eq!((r.pictures.len(), w.making.count), (2, 2));
    assert!(r.text.contains("behind-the-red-ring-"), "{}", r.text);
}
