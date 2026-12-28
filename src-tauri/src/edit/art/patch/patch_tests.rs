use super::*;
use crate::edit::art::num::Num;
use crate::edit::art::part::kinds::Kind;

fn made(v: Value) -> Result<Art, String> {
    patched(&Art::default(), &v)
}

fn figure() -> Art {
    made(json!({
        "say": "Two parts",
        "parts": [
            {"id": "body", "kind": "group", "parts": [{"id": "arm", "kind": "box", "x": 10, "w": 20, "h": 60}]},
            {"kind": "words", "text": "{0>128} files", "size": 60, "fill": "accent"}
        ]
    }))
    .unwrap()
}

#[test]
fn a_part_is_changed_by_its_name_wherever_it_lies() {
    let art = patched(
        &figure(),
        &json!({"parts": {"arm": {"turn": "sin(t * 3) * 20", "w": null}}}),
    )
    .unwrap();
    let arm = &art.parts[0].parts[0];
    assert_eq!(arm.turn, Some(Num::Says("sin(t * 3) * 20".into())));
    assert_eq!((&arm.w, &arm.h), (&None, &Some(Num::Is(60.0))));
}

#[test]
fn a_part_is_added_put_into_a_group_and_taken_away() {
    let art = patched(
        &figure(),
        &json!({"parts": {"hat": {"kind": "oval", "w": 40, "h": 20, "in": "body"}, "arm": null}}),
    );
    let art = art.unwrap();
    assert_eq!(art.parts[0].parts.len(), 1);
    assert_eq!(art.parts[0].parts[0].kind, Kind::Oval);
}

#[test]
fn colours_and_tables_are_named_as_one_likes() {
    let art = made(
        json!({"tones": {"sea": "#123456"}, "data": {"weeks": [["One", 3]]},
        "parts": [{"kind": "chart", "fill": "sea", "chart": {"kind": "columns", "data": "weeks"}}]}),
    );
    assert_eq!(art.unwrap().table("weeks")[0].value, 3.0);
}

#[test]
fn a_row_that_cannot_be_read_is_named_and_explained() {
    let why =
        |rows: Value| made(json!({"data": {"r": rows}, "parts": [{"kind": "box"}]})).unwrap_err();
    let bad = why(json!([["May", 1], {"name": "June", "vlaue": 2}]));
    assert!(
        bad.contains("data.r[1]") && bad.contains("\"more\""),
        "{bad}"
    );
    assert!(why(json!({"May": 1})).contains("list of rows"));
    assert!(why(json!([{"name": "May", "tone": "blurple"}])).contains("no colour"));
    assert!(why(json!([{"name": "May", "icon": "hammr"}])).contains("no icon"));
    let art = made(json!({"data": {"r": ["May", 4, ["June", 5]]}, "parts": [{"kind": "box"}]}));
    let rows: Vec<_> = art
        .unwrap()
        .table("r")
        .iter()
        .map(|r| (r.name.clone(), r.value))
        .collect();
    assert_eq!(rows[0], ("May".to_string(), 0.0));
    assert_eq!((rows[1].1, rows[2].1), (4.0, 5.0));
}

#[test]
fn every_part_gets_a_name() {
    assert_eq!(figure().parts[1].id, "words1");
}

#[test]
fn what_is_wrong_is_said_with_its_place() {
    let bad = |v: Value| made(v).unwrap_err();
    let part = |p: Value| bad(json!({"parts": [p]}));
    assert!(part(json!({"kind": "box", "colour": "red"})).contains("parts[0].colour"));
    assert!(part(json!({"id": "a", "kind": "box", "x": "t *"})).contains("\"a.x\""));
    assert!(part(json!({"id": "a", "kind": "box", "fill": "pinkish"})).contains("accent"));
    assert!(part(json!({"id": "a", "kind": "icon", "icon": "rockets"})).contains("rocket"));
    assert!(part(json!({"id": "a", "kind": "box", "round": [1]})).contains("a.round"));
    assert!(part(json!({"id": "a", "kind": "link", "from": "a", "to": "b"})).contains("\"b\""));
    assert!(part(json!({"id": "a", "kind": "chart", "chart": {"kind": "bars"}})).contains("table"));
    assert!(part(json!({"id": "a", "kind": "path", "d": "L3"})).contains("begin with M"));
    assert!(bad(json!({"parts": {"no": {"x": 3}}})).contains("no part \"no\""));
    assert!(bad(json!({"like": "nothing"})).contains("There are"));
    assert!(
        bad(json!({"parts": [{"id": "a", "kind": "box"}, {"id": "a", "kind": "box"}]}))
            .contains("two parts")
    );
}

#[test]
fn a_written_svg_becomes_parts_that_the_same_change_can_move() {
    let art = made(json!({
        "svg": "<svg viewBox='0 0 1000 500'><circle id='sun' cx='100' cy='100' r='40' fill='tomato'/></svg>",
        "parts": {"sun": {"y": [[0, 300], [1, 60, "out"]]}}
    }))
    .unwrap();
    assert_eq!(art.size, [1000.0, 500.0]);
    assert!(matches!(&art.parts[0].y, Some(Num::Keys(k)) if k.len() == 2));
}

#[test]
fn it_is_the_same_after_it_was_kept_and_read_again() {
    let art = figure();
    let kept = serde_json::to_string(&art).unwrap();
    assert_eq!(serde_json::from_str::<Art>(&kept).unwrap(), art);
}

#[test]
fn a_part_can_change_its_group_but_never_lie_in_itself() {
    let into = |id: &str, group: &str| {
        let mut parts = serde_json::Map::new();
        parts.insert(id.into(), json!({ "in": group }));
        patched(&figure(), &json!({ "parts": parts }))
    };
    let art = into("words1", "body").unwrap();
    assert_eq!((art.parts.len(), art.parts[0].parts.len()), (1, 2));
    assert_eq!(into("arm", "body").unwrap(), figure());
    assert!(into("body", "body").unwrap_err().contains("a part of it"));
}

#[test]
fn a_chart_without_the_name_of_its_table_keeps_what_it_holds_up() {
    let art = made(json!({
        "data": {"files": [["May", 3], ["June", 5]]},
        "parts": [{"id": "c", "kind": "chart", "chart": {"kind": "bars", "focus": ["June"]}}]
    }))
    .unwrap();
    let focus = |a: &Art| a.parts[0].chart.as_ref().unwrap().focus.clone();
    let moved = patched(&art, &json!({"parts": {"c": {"x": 40}}})).unwrap();
    assert_eq!(focus(&moved), ["June"]);
    let other = json!({"data": {"files": [["July", 3]]}});
    assert!(focus(&patched(&moved, &other).unwrap()).is_empty());
}

#[test]
fn a_stage_holds_bodies_and_no_paper() {
    let stage = |inner: Value| made(json!({"parts": [{"kind": "stage", "parts": [inner]}]}));
    let art = stage(json!({
        "kind": "solid", "shape": "cone", "z": 40, "deep": "t * 10", "stuff": "glass",
        "joints": {"Left arm": {"tip": [[0, 0], [1, 40]]}}
    }))
    .unwrap();
    let text = serde_json::to_string(&art).unwrap();
    assert_eq!(serde_json::from_str::<Art>(&text).unwrap(), art);
    assert!(
        text.contains("\"z\":40") && !text.contains("solid\":{"),
        "{text}"
    );
    let chart = stage(json!({"kind": "chart", "chart": {"kind": "bars"}}));
    assert!(chart.unwrap_err().contains("cannot stand in a stage"));
    let endless = stage(json!({"kind": "paper"}));
    assert!(endless.unwrap_err().contains("cannot stand in a stage"));
    let bent = stage(json!({"kind": "box", "joints": {"arm": {"bend": 3}}}));
    assert!(bent.unwrap_err().contains("bend"));
    let slow =
        made(json!({"parts": [{"kind": "stage", "eye": {"tip": 3, "turn": [[0, 1, "slowly"]]}}]}));
    let slow = slow.unwrap_err();
    assert!(
        slow.contains(".eye.turn") && slow.contains("spring"),
        "{slow}"
    );
    let faulty = stage(json!({"kind": "box", "z": "wobble(3)"}));
    assert!(faulty.unwrap_err().contains(".z\""));
}

#[test]
fn parts_lie_only_in_what_can_hold_them() {
    let two = json!({"parts": [{"id": "title", "kind": "words", "text": "Hi"}, {"id": "card", "kind": "box"}]});
    let art = made(two).unwrap();
    let old = patched(&art, &json!({"parts": {"title": {"in": "card"}}})).unwrap_err();
    assert!(old.contains("\"card\"") && old.contains("group"), "{old}");
    let new = json!({"parts": {"more": {"kind": "oval", "in": "card"}}});
    assert!(patched(&art, &new).unwrap_err().contains("group"));
    let inner = json!({"parts": [{"id": "card", "kind": "box", "parts": [{"kind": "oval"}]}]});
    assert!(made(inner).unwrap_err().contains("group"));
}

#[test]
fn a_line_needs_points_or_two_formulas_that_make_sense() {
    let line = |v: Value| made(json!({"parts": [v]}));
    let wave = json!({"id": "wave", "kind": "line", "curve": ["u * 1600", "450 + 90 * sin(u * 40 - t * 6)"]});
    let art = line(wave).unwrap();
    let text = serde_json::to_string(&art).unwrap();
    assert_eq!(serde_json::from_str::<Art>(&text).unwrap(), art);
    let bad = line(json!({"id": "wave", "kind": "line", "curve": ["u * 1600", "wobble(u)"]}));
    assert!(bad.unwrap_err().contains("\"wave.curve\""));
    let none = line(json!({"id": "wave", "kind": "line"}));
    assert!(none.unwrap_err().contains("or a curve"));
    let moving =
        json!({"kind": "line", "points": [["t * 4", 0], [10, [[0, 1], [1, 9, "linear"]]]]});
    assert!(line(moving).is_ok());
    let lost = line(json!({"kind": "line", "points": [["u", 0], [10, 1]]}));
    assert!(lost.unwrap_err().contains("points"));
}
