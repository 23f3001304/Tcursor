use crate::ai::director::draft::blocks::{blocks, line};
use crate::ai::director::ops::build::{build, Facts};
use crate::edit::model::EditDoc;
use crate::edit::ops::api::apply;
use serde_json::{json, Value};

fn made(doc: &mut EditDoc, op: Value) -> Result<(), String> {
    let facts = Facts {
        doc: &doc.clone(),
        dur_ms: 60_000,
        has_webcam: false,
        shot: None,
    };
    for op in build(&op, &facts)? {
        apply(doc, op);
    }
    Ok(())
}

#[test]
fn a_graphic_is_made_from_a_ready_one_and_changed_by_its_parts() {
    let mut doc = EditDoc::default();
    let op = json!({"do": "graphic", "from": 1, "to": 6, "like": "bars", "art": {
        "say": "Where time goes", "data": {"rows": [["Build", 8], ["Test", 3]]}}});
    made(&mut doc, op).unwrap();
    let art = doc.looks[0].art.as_deref().unwrap();
    assert_eq!(art.table("rows").len(), 2);
    let id = doc.looks[0].id.clone();
    let op =
        json!({"do": "change", "id": id, "to": 7, "art": {"parts": {"title": {"text": "New"}}}});
    made(&mut doc, op).unwrap();
    let k = &doc.looks[0];
    let art = k.art.as_deref().unwrap();
    assert_eq!(k.end_ms, 7000);
    assert!(art.all().iter().any(|p| p.text == "New"));
    assert_eq!(art.table("rows")[0].value, 8.0);
    let said = line(&blocks(&doc)[0]);
    assert!(
        said.starts_with("graphic look0 \"Where time goes\": 1"),
        "{said}"
    );
}

#[test]
fn what_is_wrong_with_a_graphic_is_said() {
    let mut doc = EditDoc::default();
    let mut why = |art: Value| {
        made(
            &mut doc,
            json!({"do": "graphic", "from": 1, "to": 6, "art": art}),
        )
        .unwrap_err()
    };
    assert!(why(json!({"say": "Empty"})).contains("no \"parts\""));
    assert!(why(json!({"parts": [{"kind": "box"}]})).contains("\"say\""));
    let bad = why(json!({"say": "A", "parts": [{"kind": "box", "x": "tt * 2"}]}));
    assert!(bad.contains("tt"), "{bad}");
    assert!(why(json!({"like": "no-such"})).contains("big-number"));
}

#[test]
fn a_graphic_is_no_plain_look() {
    let mut doc = EditDoc::default();
    let op = json!({"do": "look", "look": "graphic", "from": 1, "to": 3});
    assert!(made(&mut doc, op).unwrap_err().contains("op \"graphic\""));
}
