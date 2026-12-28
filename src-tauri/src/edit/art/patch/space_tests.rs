use super::*;
use serde_json::json;

fn made(parts: Value) -> Result<Art, String> {
    patched(&Art::default(), &json!({ "parts": parts }))
}

fn room(more: Value, flat: Value) -> Result<Art, String> {
    let mut stage = json!({"id": "s", "kind": "stage", "parts": [
        {"id": "a", "kind": "box"},
        {"id": "way", "kind": "line", "points": [[0, 0, 40], [100, 0], [200, 50, -30]]}
    ]});
    let more = more.as_object().unwrap().clone();
    stage.as_object_mut().unwrap().extend(more);
    made(json!([stage, flat]))
}

#[test]
fn what_a_room_can_do_is_kept_as_it_was_written() {
    let eye = json!({"focus": 0.5, "sharp": "a", "far": 20, "drift": 0.4, "views": [
        {"at": 3, "on": "way:2", "size": 0.4}, {"at": 0, "on": "a", "turn": -20, "secs": 2}
    ]});
    let tag = json!({"id": "tag", "kind": "words", "text": "A", "pin": {"to": "a", "y": -20, "line": "ink"}});
    let art = room(
        json!({"eye": eye, "shutter": 0.5, "cut": {"z": 0, "fill": "#ff5a1f"}}),
        tag,
    )
    .unwrap();
    let text = serde_json::to_string(&art).unwrap();
    assert_eq!(serde_json::from_str::<Art>(&text).unwrap(), art);
    assert!(text.contains("[[0.0,0.0,40.0],[100.0,0.0],"), "{text}");
    let views = &art.parts[0].solid.eye.as_ref().unwrap().views;
    assert_eq!([views[0].at, views[1].at], [0.0, 3.0], "in their order");
}

#[test]
fn a_copy_is_said_by_its_number() {
    use crate::edit::art::part::stage::copy;
    assert_eq!(copy("bar:3"), ("bar", Some(2)));
    assert_eq!(copy("bar"), ("bar", None));
    assert_eq!(copy("a:b"), ("a:b", None));
}

#[test]
fn a_flat_drawing_says_nothing_about_rooms() {
    let art = made(json!([{"kind": "line", "points": [[0, 0], [5, 9]]}, {"kind": "stage"}]));
    let text = serde_json::to_string(&art.unwrap()).unwrap();
    for key in [
        "cut", "shell", "apart", "pin", "stream", "curl", "shutter", "eye",
    ] {
        assert!(!text.contains(key), "{key} in {text}");
    }
}

#[test]
fn what_is_wrong_in_a_room_is_said_with_its_place() {
    let none = json!({"kind": "box"});
    let pin = |to: &str| json!({"id": "tag", "kind": "words", "text": "A", "pin": {"to": to}});
    let stream = json!({"kind": "box", "stream": {}});
    for (more, flat, word) in [
        (json!({}), pin("lamp"), "tag.pin.to"),
        (json!({"eye": {"on": "lamp"}}), none.clone(), "eye.on"),
        (json!({"eye": {"sharp": "lamp"}}), none.clone(), "eye.sharp"),
        (
            json!({"eye": {"views": [{"on": "lamp"}]}}),
            none.clone(),
            "eye.views.on",
        ),
        (json!({"cut": {"fill": "loud"}}), none.clone(), "s.cut.fill"),
        (json!({"cut": {"z": "wobble(1)"}}), none.clone(), "cut.z"),
        (json!({"apart": {"axis": "w"}}), none.clone(), "apart"),
        (json!({"cut": {"w": 1}}), none.clone(), "w"),
        (json!({}), stream, "along"),
    ] {
        let said = room(more, flat).unwrap_err();
        assert!(said.contains(word), "{word}: {said}");
    }
    let early = made(json!([pin("a"), {"kind": "stage", "parts": [{"id": "a", "kind": "box"}]}]));
    assert!(early.unwrap_err().contains("after the stage"));
    let inside = made(json!([{"id": "s", "kind": "stage", "parts": [pin("s")]}]));
    assert!(inside.unwrap_err().contains("flat"));
}

#[test]
fn numbers_of_a_room_stay_where_they_make_sense() {
    let views: Vec<Value> = (0..40)
        .map(|i| json!({"at": i, "secs": -3, "zoom": 900}))
        .collect();
    let more = json!({"shutter": 9, "eye": {"focus": 7, "views": views}, "apart": {"much": -4}});
    let art = room(more, json!({"kind": "box"})).unwrap();
    let s = &art.parts[0].solid;
    let eye = s.eye.as_ref().unwrap();
    assert_eq!(eye.views.len(), 24);
    let text = serde_json::to_string(&(s, &eye.views[0])).unwrap();
    for part in [
        "\"shutter\":1",
        "\"focus\":1",
        "\"much\":0",
        "\"zoom\":50",
        "\"secs\":0.0",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
}

#[test]
fn a_floor_with_a_colour_is_kept_and_one_without_is_written_as_before() {
    let floor = |said: Value| {
        let art = room(json!({ "floor": said }), json!({"kind": "box"}))?;
        Ok::<_, String>(serde_json::to_string(&art.parts[0].solid.floor).unwrap())
    };
    assert_eq!(floor(json!({"alpha": 0.5})).unwrap(), "{\"alpha\":0.5}");
    let own = floor(json!({"y": 700, "fill": "ground", "mirror": 7})).unwrap();
    assert!(
        own.contains("\"fill\":\"ground\"") && own.contains("\"mirror\":1"),
        "{own}"
    );
    assert!(floor(json!({"fill": "loud"}))
        .unwrap_err()
        .contains("s.floor.fill"));
}
