use super::*;
use crate::edit::clip::Clip;
use crate::edit::look::Look;
use crate::edit::ops::api::apply;
use serde_json::{json, Value};

fn doc() -> EditDoc {
    EditDoc {
        clip_ms: 10_000,
        ..EditDoc::default()
    }
}

fn run(doc: &mut EditDoc, op: serde_json::Value) {
    apply(doc, serde_json::from_value(op).expect("an operation"));
}

fn with_card() -> EditDoc {
    let mut d = doc();
    run(
        &mut d,
        json!({"op": "add_object", "name": "Card", "rect": [0.2, 0.2, 0.3, 0.3], "round": 12}),
    );
    d
}

#[test]
fn a_new_object_is_there_for_the_whole_recording() {
    let mut d = with_card();
    assert_eq!(d.objects[0].id, "o1");
    assert_eq!((d.objects[0].start_ms, d.objects[0].end_ms), (0, 10_000));
    run(
        &mut d,
        json!({"op": "add_object", "of": "cam", "kind": "person"}),
    );
    assert_eq!(
        (d.objects[1].id.as_str(), d.objects[1].name.as_str()),
        ("o2", "Object 2")
    );
}

#[test]
fn a_change_leaves_the_rest_as_it_is() {
    let mut d = with_card();
    run(
        &mut d,
        json!({"op": "update_object", "id": "o1", "name": "  ", "start_ms": 2000}),
    );
    let o = &d.objects[0];
    assert_eq!((o.name.as_str(), o.start_ms, o.round), ("Card", 2000, 12.0));
}

#[test]
fn an_object_is_there_for_as_long_as_what_is_for_it() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op": "add_object", "rect": [0.2, 0.2, 0.3, 0.3], "at_ms": 5000, "start_ms": 5000, "end_ms": 5000}),
    );
    let span = |d: &EditDoc| (d.objects[0].start_ms, d.objects[0].end_ms);
    assert_eq!(span(&d), (5000, 5000));
    let look = json!({"op": "add_look", "look": "sunlight", "start_ms": 4000, "end_ms": 7000, "only": {"object": "o1"}});
    run(&mut d, look);
    assert_eq!(span(&d), (3000, 8000));
    // A block that moves a little does not change it, one that goes farther does.
    run(
        &mut d,
        json!({"op": "update_look", "id": "look0", "start_ms": 4800, "end_ms": 7800}),
    );
    assert_eq!(span(&d), (3000, 8000));
    run(
        &mut d,
        json!({"op": "update_look", "id": "look0", "end_ms": 9500}),
    );
    assert_eq!(span(&d), (3000, 10_000));

    run(
        &mut d,
        json!({"op": "add_effect", "kind": "spotlight", "start_ms": 500, "end_ms": 1500}),
    );
    let id = d.effects[0].id.clone();
    run(
        &mut d,
        json!({"op": "update_effect", "id": id, "object": "o1"}),
    );
    assert_eq!(span(&d), (0, 10_000));
}

#[test]
fn an_effect_for_the_whole_video_needs_its_object_all_the_time() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op": "add_object", "rect": [0.2, 0.2, 0.3, 0.3], "at_ms": 5000, "start_ms": 5000, "end_ms": 5000}),
    );
    run(
        &mut d,
        json!({"op": "add_look", "look": "sunlight", "start_ms": 4000, "end_ms": 7000, "whole": true, "only": {"object": "o1"}}),
    );
    assert_eq!((d.objects[0].start_ms, d.objects[0].end_ms), (0, 10_000));
}

#[test]
fn an_effect_can_only_be_for_an_object_there_is() {
    let mut d = with_card();
    let look = |id: &str| {
        json!({"op": "add_look", "look": "sunlight", "start_ms": 0, "end_ms": 4000,
        "only": {"object": id, "rest": true}})
    };
    run(&mut d, look("o1"));
    run(&mut d, look("o7"));
    assert_eq!(d.looks[0].only.as_ref().map(|o| o.rest), Some(true));
    assert_eq!(d.looks[1].only, None);
    run(
        &mut d,
        json!({"op": "update_look", "id": "look0", "only": null}),
    );
    assert_eq!(d.looks[0].only, None);
}

#[test]
fn an_object_that_is_removed_lets_go_of_its_effects() {
    let mut d = with_card();
    run(
        &mut d,
        json!({"op": "add_look", "look": "sunlight", "start_ms": 0, "end_ms": 4000, "only": {"object": "o1"}}),
    );
    run(&mut d, json!({"op": "remove_object", "id": "o1"}));
    assert!(d.objects.is_empty() && d.looks.len() == 1 && d.looks[0].only.is_none());
}

#[test]
fn a_drawing_shows_all_of_its_picture_once_the_object_is_gone() {
    let mut d = with_card();
    let parts = json!([{"id": "g", "kind": "group", "parts": [{"id": "p", "kind": "picture", "asset": "@screen", "only": "o1"}]}]);
    let art = json!({"say": "A card", "parts": parts});
    run(
        &mut d,
        json!({"op": "add_look", "look": "graphic", "start_ms": 0, "end_ms": 4000, "art": art}),
    );
    let only = |d: &EditDoc| {
        d.looks[0].art.as_ref().unwrap().parts[0].parts[0]
            .shown
            .only
            .clone()
    };
    assert_eq!(only(&d), "o1");
    run(&mut d, json!({"op": "remove_object", "id": "o1"}));
    assert_eq!(only(&d), "");
}

#[test]
fn an_object_ends_with_the_recording_and_not_in_a_scene() {
    let mut d = with_card();
    d.clip_ms = 10_000;
    let clip = |id: &str, src_in_ms, src_out_ms| Clip {
        id: id.into(),
        src_in_ms,
        src_out_ms,
        transition_in_ms: 0,
    };
    d.clips = vec![clip("c0", 0, 10_000), clip("s0", 10_000, 16_000)];
    let look = |from: u32, to: u32| json!({"op": "add_look", "look": "sunlight", "start_ms": from, "end_ms": to, "only": {"object": "o1"}});
    run(&mut d, look(6000, 9500));
    assert_eq!(d.objects[0].end_ms, 10_000);
    let was = d.objects.clone();
    run(&mut d, look(11_000, 14_000));
    assert_eq!(d.objects, was, "a scene shows nothing of it");
}

fn graphic(id: &str, at: (u32, u32), come: Value) -> Look {
    let mut p = json!({"id": "card", "kind": "picture", "asset": "@screen", "only": "o1"});
    if !come.is_null() {
        p["only"] = "".into();
        p["come"] = come;
    }
    let art = json!({"parts": [p]});
    let k = json!({"id": id, "look": "graphic", "start_ms": at.0, "end_ms": at.1, "art": art});
    serde_json::from_value(k).unwrap()
}

#[test]
fn what_goes_over_into_the_next_graphic_is_there_a_little_longer() {
    let mut d = with_card();
    (d.objects[0].start_ms, d.objects[0].end_ms) = (1000, 3000);
    d.looks = vec![
        graphic("look0", (1000, 3000), Value::Null),
        graphic("look1", (3000, 6000), json!({"how": "carry"})),
    ];
    cover(&mut d);
    assert_eq!((d.objects[0].start_ms, d.objects[0].end_ms), (1000, 5000));
}

#[test]
fn graphics_that_go_on_into_each_other_are_for_the_same_object() {
    let mut d = with_card();
    let carry = || json!({"how": "carry"});
    d.looks = vec![
        graphic("look0", (0, 2000), Value::Null),
        graphic("look1", (2000, 4000), carry()),
        graphic("look2", (4000, 6000), carry()),
        graphic("look3", (7000, 9000), carry()),
    ];
    let only = |d: &EditDoc| d.looks.iter().map(|k| k.only.is_some()).collect::<Vec<_>>();
    let behind = json!({"object": "o1", "rest": true});
    run(
        &mut d,
        json!({"op": "update_look", "id": "look1", "only": behind}),
    );
    assert_eq!(only(&d), [true, true, true, false]);
    run(
        &mut d,
        json!({"op": "update_look", "id": "look2", "end_ms": 5900}),
    );
    assert_eq!(only(&d), [true, true, true, false]);
    run(
        &mut d,
        json!({"op": "update_look", "id": "look2", "only": null}),
    );
    assert_eq!(only(&d), [false; 4]);
}
