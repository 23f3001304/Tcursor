use crate::ai::director::draft::keep::replay;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool, Reply};
use crate::edit::object::Kind;
use crate::edit::ops::api::{apply, EditOp};
use serde_json::{json, Value};

fn ask(w: &mut Workspace, name: &str, given: Value) -> Reply {
    run(tool(name).unwrap(), w, &given)
}

fn grey(w: &mut Workspace, only: Value) -> Reply {
    let op = json!({"do": "look", "look": "tilt", "from": 4, "to": 9, "only": only});
    ask(w, "apply", json!({"why": "Only the card", "ops": [op]}))
}

fn found(w: &mut Workspace) -> Reply {
    let given = json!({"name": "Card", "at": 5, "box": [0.25, 0.25, 0.2, 0.2], "to": 20});
    ask(w, "find_object", given)
}

#[test]
fn a_box_becomes_an_object_and_is_shown() {
    let (mut w, _) = workspace();
    let r = found(&mut w);
    assert!(!r.error && r.pictures.len() == 1, "{}", r.text);
    let said = "o1 is \"Card\": a box on the screen, [0.25, 0.25, 0.2, 0.2], corners 12 round.";
    assert!(r.text.starts_with(said), "{}", r.text);
    let o = &w.draft.objects[0];
    assert_eq!(
        (o.kind, o.at_ms, o.start_ms, o.end_ms),
        (Kind::Box, 5000, 5000, 20_000)
    );
    let plan = w.plan();
    assert_eq!(
        (plan.steps[0].what.as_str(), plan.steps[0].at_ms),
        ("object \"Card\"", 5000)
    );

    let r = ask(
        &mut w,
        "find_object",
        json!({"name": "Card", "at": 6, "id": "o1", "points": [[0.4, 0.4]]}),
    );
    assert!(!r.error, "{}", r.text);
    assert_eq!(w.draft.objects.len(), 1);
    assert_eq!(w.draft.objects[0].kind, Kind::Thing);
}

#[test]
fn one_point_on_a_page_is_the_card_and_it_says_how_to_find_less() {
    let (mut w, _) = workspace();
    let given = json!({"name": "Card", "at": 5, "points": [[0.85, 0.2]]});
    let r = ask(&mut w, "find_object", given);
    assert!(
        !r.error && r.text.contains("a box on the screen"),
        "{}",
        r.text
    );
    assert!(
        r.text.contains("give two points on that thing"),
        "{}",
        r.text
    );
    let given = json!({"name": "Shoe", "at": 5, "points": [[0.85, 0.2], [0.87, 0.2]]});
    let r = ask(&mut w, "find_object", given);
    assert!(r.text.contains("an outline on the screen"), "{}", r.text);
}

#[test]
fn what_cannot_be_found_says_what_to_do() {
    let (mut w, _) = workspace();
    let mut why = |given: Value| {
        let r = ask(&mut w, "find_object", given);
        assert!(r.error, "{}", r.text);
        r.text
    };
    assert!(why(json!({"name": "It", "at": 5})).contains("look_at_screen"));
    assert!(why(json!({"name": "Me", "at": 5, "of": "camera"})).contains("no webcam"));
    assert!(why(json!({"name": "It", "at": 5, "words": "Buy"})).contains("says \"Buy\""));
    assert!(
        why(json!({"name": "It", "at": 5, "id": "o9", "points": [[0.1, 0.1]]}))
            .contains("no object")
    );
    assert!(w.draft.objects.is_empty() && w.steps.is_empty());
}

#[test]
fn a_look_is_for_an_object_that_is_there() {
    let (mut w, _) = workspace();
    let r = grey(&mut w, json!({"object": "o1"}));
    assert!(
        r.error && r.text.contains("find_object first"),
        "{}",
        r.text
    );
    found(&mut w);
    let r = grey(&mut w, json!({"object": "o1", "rest": true, "soft": 6}));
    assert!(
        r.text
            .contains("only {\"object\":\"o1\",\"rest\":true,\"soft\":6.0}"),
        "{}",
        r.text
    );
    let list = ask(&mut w, "list_objects", Value::Null).text;
    assert!(
        list.contains("o1 \"Card\"") && list.contains("used by look0"),
        "{list}"
    );

    let again = json!({"do": "change", "id": "look0", "only": {"object": "all"}});
    ask(
        &mut w,
        "apply",
        json!({"why": "Everything", "ops": [again]}),
    );
    assert_eq!(w.draft.looks[0].only, None);
    let gone = json!({"do": "remove", "ids": ["o1"]});
    ask(&mut w, "apply", json!({"why": "Not needed", "ops": [gone]}));
    assert!(w.draft.objects.is_empty());
}

#[test]
fn a_kept_plan_never_takes_an_object_of_the_user_for_its_own() {
    let (mut w, _) = workspace();
    let start = w.draft.clone();
    found(&mut w);
    grey(&mut w, json!({"object": "o1"}));
    let plan = w.plan();

    let mut doc = start.clone();
    apply(
        &mut doc,
        EditOp::AddObject {
            with: Default::default(),
        },
    );
    assert!(replay(&mut doc, &plan, &[]).is_empty());
    assert_eq!(doc.objects.len(), 2);
    assert_eq!(doc.looks[0].only.as_ref().unwrap().object, "o2");

    // Without its object the look is not for everything: it is not there.
    let mut doc = start;
    replay(&mut doc, &plan, &["s1".into()]);
    assert!(doc.objects.is_empty() && doc.looks.is_empty());
}

#[test]
fn a_look_for_an_object_the_user_has_removed_is_reported() {
    let (mut w, _) = workspace();
    apply(
        &mut w.draft,
        EditOp::AddObject {
            with: Default::default(),
        },
    );
    let mut doc = w.draft.clone();
    grey(&mut w, json!({"object": "o1"}));
    let plan = w.plan();
    apply(&mut doc, EditOp::RemoveObject { id: "o1".into() });
    assert_eq!(replay(&mut doc, &plan, &[]), ["Only the card"]);
    assert!(doc.looks.is_empty());
}

fn card(w: &mut Workspace, at: [u32; 2], more: Value, only: Value) -> Reply {
    let mut p = json!({"id": "card", "kind": "box", "w": 400, "h": 300, "fill": "#ff5500"});
    if more.is_object() {
        p["come"] = more;
    }
    let mut op = json!({"do": "graphic", "from": at[0], "to": at[1], "art": {"say": "A card", "parts": [p]}});
    if only.is_object() {
        op["only"] = only;
    }
    ask(w, "apply", json!({"why": "A card behind it", "ops": [op]}))
}

#[test]
fn graphics_that_go_on_into_each_other_are_for_the_same_object() {
    let (mut w, _) = workspace();
    found(&mut w);
    let behind = || json!({"object": "o1", "rest": true});
    let carry = || json!({"how": "carry", "secs": 1});
    assert!(!card(&mut w, [5, 8], Value::Null, behind()).error);
    let r = card(&mut w, [8, 11], carry(), Value::Null);
    let why = "would jump to the other side of it";
    assert!(r.error && r.text.contains(why), "{}", r.text);
    assert_eq!(w.draft.looks.len(), 1);
    let r = card(&mut w, [8, 11], carry(), behind());
    assert!(!r.error, "{}", r.text);

    // A change of one is a change of both.
    let id = w.draft.looks[0].id.clone();
    let op = json!({"do": "change", "id": id, "only": {"object": "o1"}});
    let r = ask(
        &mut w,
        "apply",
        json!({"why": "In front of it", "ops": [op]}),
    );
    assert!(!r.error, "{}", r.text);
    let rest: Vec<_> = w
        .draft
        .looks
        .iter()
        .map(|k| k.only.as_ref().unwrap().rest)
        .collect();
    assert_eq!(rest, [false, false]);
}

#[test]
fn there_are_no_objects_in_a_scene() {
    let (mut w, _) = workspace();
    found(&mut w);
    let recorded = w.take.dur_ms / 1000;
    let op = json!({"do": "scene", "at": recorded, "secs": 6});
    let r = ask(&mut w, "apply", json!({"why": "A drawn end", "ops": [op]}));
    assert!(!r.error, "{}", r.text);
    let r = card(
        &mut w,
        [recorded + 1, recorded + 5],
        Value::Null,
        json!({"object": "o1"}),
    );
    assert!(
        r.error && r.text.contains("shows nothing of the recording"),
        "{}",
        r.text
    );
    let given = json!({"name": "Card", "at": recorded + 2, "box": [0.2, 0.2, 0.3, 0.3]});
    let r = ask(&mut w, "find_object", given);
    assert!(r.error && r.text.contains("no recording"), "{}", r.text);
}
