use super::*;
use crate::edit::art::ready::graphics::graphics;
use crate::edit::art::when::When;
use serde_json::json;

fn made(v: Value) -> Result<Art, String> {
    patched(&Art::default(), &v)
}

fn mixed() -> Art {
    made(json!({"style": "paper", "parts": [
        {"id": "left", "kind": "graphic", "w": 700, "h": 400, "art": {"like": "columns"}},
        {"id": "side", "kind": "group", "parts": [
            {"id": "seal", "kind": "graphic", "w": 300, "h": 300, "art": {"like": "badge"}}
        ]}
    ]}))
    .unwrap()
}

fn inner<'a>(art: &'a Art, id: &str) -> &'a Art {
    let part = art.all().into_iter().find(|p| p.id == id).unwrap();
    part.art.as_deref().unwrap()
}

#[test]
fn a_ready_made_one_in_another_lies_on_its_ground_and_wears_its_colours() {
    let art = mixed();
    for id in ["left", "seal"] {
        let own = inner(&art, id);
        assert!(!own.parts.is_empty(), "{id}");
        assert_eq!((&own.behind.tone, own.style.as_str()), (&None, ""), "{id}");
    }
    let own = json!({"like": "drive", "style": "night", "behind": {"tone": "ground", "much": 1}});
    let art = made(json!({"parts": [{"id": "a", "kind": "graphic", "art": own}]})).unwrap();
    let own = inner(&art, "a");
    assert!(own.behind.hides() && own.style == "night");
}

#[test]
fn it_is_changed_like_any_other_and_the_rest_of_it_stays() {
    let was = mixed();
    let rows = json!([["May", 4], ["June", 9]]);
    let table = inner(&was, "left").data.keys().next().unwrap().clone();
    let change = json!({"parts": {
        "left": {"art": {"data": {table.as_str(): rows}}},
        "seal": {"x": 40}
    }});
    let now = patched(&was, &change).unwrap();
    assert_eq!(inner(&now, "left").table(&table)[1].value, 9.0);
    assert_eq!(inner(&now, "left").parts[0], inner(&was, "left").parts[0]);
    assert_eq!(inner(&now, "seal"), inner(&was, "seal"));
    let text = serde_json::to_string(&now).unwrap();
    assert_eq!(serde_json::from_str::<Art>(&text).unwrap(), now);
}

#[test]
fn what_is_wrong_in_it_is_said_with_its_part() {
    let why = |art: Value| {
        let part = json!([{"id": "left", "kind": "graphic", "art": art}]);
        made(json!({ "parts": part })).unwrap_err()
    };
    let bad = why(json!({"parts": [{"kind": "box", "colour": "ink"}]}));
    assert!(bad.contains("\"left\"") && bad.contains("colour"), "{bad}");
    let bad = why(json!({"like": "no-such-thing"}));
    assert!(bad.contains("\"left\""), "{bad}");
    assert!(why(Value::Null).contains("needs its drawing"));
}

#[test]
fn drawings_do_not_lie_in_each_other_without_an_end() {
    let nest = |deep: usize| {
        let leaf = json!({"parts": [{"kind": "box"}]});
        (0..deep).fold(
            leaf,
            |a, _| json!({"parts": [{"kind": "graphic", "art": a}]}),
        )
    };
    assert!(made(nest(3)).is_ok());
    let bad = made(nest(4)).unwrap_err();
    assert!(bad.contains("deep"), "{bad}");
}

#[test]
fn every_ready_made_graphic_can_be_a_part_of_another() {
    for g in graphics() {
        let part =
            json!([{"id": "a", "kind": "graphic", "w": 800, "h": 450, "art": {"like": g.key}}]);
        let art = made(json!({ "parts": part })).unwrap_or_else(|e| panic!("{}: {e}", g.key));
        let alone = made(json!({"like": g.key})).unwrap();
        assert_eq!(inner(&art, "a").parts, alone.parts, "{}", g.key);
    }
}

#[test]
fn words_of_the_narration_are_counted_from_the_outer_one() {
    let mut art = made(
        json!({"parts": [{"id": "a", "kind": "graphic", "come": {"how": "up", "at": 2},
        "art": {"parts": [{"kind": "box", "come": {"how": "up", "at": "push"}}]}}]}),
    )
    .unwrap();
    let hear = |w: &mut When, _| {
        if w.cue.is_some() {
            w.secs = 5.0;
        }
    };
    art.whens(&mut |w, l| hear(w, l));
    let at = |a: &Art| a.parts[0].come.as_ref().unwrap().at.secs;
    assert_eq!((at(&art), at(inner(&art, "a"))), (2.0, 3.0));
    let mut heard = Vec::new();
    art.whens(&mut |w, _| heard.extend(w.cue.is_some().then_some(w.secs)));
    assert_eq!(heard, [5.0], "and it is told back as it was heard");
}
