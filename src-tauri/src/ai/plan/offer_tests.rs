use super::*;
use crate::ai::context::items::tests::doc;
use crate::ai::plan::field::Field::*;
use crate::ai::plan::field::{LAYOUTS, PLACES, SIZES, STYLES};
use crate::ai::plan::mapping::tests::Stage;
use crate::ai::plan::schema::RENDERABLE_KINDS;
use crate::edit::text::{TextAnchor, TextKind, TextSize};
use serde_json::Value;

fn sample(f: Field) -> &'static str {
    match f {
        From => "10",
        To => "14",
        Rect => "[0.2,0.2,0.3,0.3]",
        Scale => "3",
        Glide => "1.5",
        Layout => "\"presenter\"",
        Factor => "4",
        Style => "\"callout\"",
        Words => "\"Hi\"",
        Sub => "\"there\"",
        Place => "\"top_left\"",
        Size => "\"xs\"",
        Strength => "80",
    }
}
fn schema(asked: bool, items: &Items) -> Value {
    serde_json::to_value(Offer { asked, items }.schema()).unwrap()
}
fn variants(v: &Value) -> &Vec<Value> {
    v["properties"]["edits"]["items"]["anyOf"]
        .as_array()
        .unwrap()
}
fn kinds(v: &Value) -> Vec<&str> {
    let mut out: Vec<&str> = variants(v)
        .iter()
        .map(|x| x["properties"]["kind"]["enum"][0].as_str().unwrap())
        .collect();
    out.dedup();
    out
}

#[test]
fn every_kind_the_editor_renders_is_offered_when_asked() {
    let items = Items::of(&doc(), 60_000, &[]);
    let v = schema(true, &items);
    let got = kinds(&v);
    for k in RENDERABLE_KINDS {
        assert!(got.contains(&k.name()), "{k:?} is never offered");
    }
}

#[test]
fn without_a_request_only_the_kinds_the_user_need_not_ask_for() {
    let v = schema(false, &Items::of(&doc(), 60_000, &[]));
    assert_eq!(
        kinds(&v),
        ["zoom", "layout", "spotlight", "cut", "speed", "trim"]
    );
}

#[test]
fn an_id_can_only_be_one_that_exists_and_with_no_edits_there_is_nothing_to_change() {
    let v = schema(true, &Items::of(&doc(), 60_000, &[]));
    let remove = variants(&v)
        .iter()
        .find(|x| x["properties"]["kind"]["enum"][0] == "remove")
        .unwrap();
    let mut ids: Vec<&str> = remove["properties"]["id"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    ids.sort();
    assert_eq!(ids, ["b1", "c1", "p1", "s1", "t1", "z1", "z2"]);
    let empty = Items::default();
    let v = schema(true, &empty);
    let kinds = kinds(&v);
    assert!(kinds
        .iter()
        .all(|k| !k.starts_with("change") && !k.starts_with("remove")));
    let lines = Offer {
        asked: true,
        items: &empty,
    }
    .lines();
    assert!(!lines.contains("\"id\""));
}

#[test]
fn the_model_says_what_it_is_about_before_it_chooses() {
    let items = Items::default();
    let offer = Offer {
        asked: true,
        items: &items,
    };
    let s = serde_json::to_string(&offer.schema()).unwrap();
    assert!(s.contains(r#""required":["plan","edits","note"]"#));
    assert!(s.starts_with(r#"{"type":"object","properties":{"plan":"#));
}

#[test]
fn a_change_always_carries_at_least_one_new_value() {
    let v = schema(true, &Items::of(&doc(), 60_000, &[]));
    for x in variants(&v) {
        let must = x["required"].as_array().unwrap();
        if x["properties"]["kind"]["enum"][0] == "change" {
            assert_eq!(must.len(), 4, "kind, id, one value, why: {x}");
        }
        if x["properties"]["kind"]["enum"][0] == "change_all" {
            assert_eq!(must.len(), 6, "kind, what, after, before, one value, why");
        }
    }
}

#[test]
fn the_prompt_the_schema_and_the_reader_agree_on_every_field() {
    let items = Items::of(&doc(), 60_000, &[]);
    let offer = Offer {
        asked: true,
        items: &items,
    };
    let lines = offer.lines();
    for s in &SHAPES {
        let head = format!("{{\"kind\":\"{}\"", s.kind.name());
        let line = lines.lines().find(|l| l.starts_with(&head)).unwrap();
        let mut edit = head.clone();
        for f in s.needs.iter().chain(s.may) {
            assert!(line.contains(&format!("\"{}\"", f.name())), "{line}");
            edit.push_str(&format!(",\"{}\":{}", f.name(), sample(*f)));
        }
        let got = Stage::default().edits(&format!("{edit},\"why\":\"\"}}"));
        assert_eq!(got.len(), 1, "{edit}");
        assert_eq!(got[0].kind, s.kind);
    }
    let fields = offer.fields();
    let v = serde_json::to_string(&offer.schema()).unwrap();
    for f in fields {
        assert!(v.contains(&format!("\"{}\":{{", f.name())));
    }
}

#[test]
fn every_field_an_item_may_change_really_changes_it() {
    for item in Items::of(&doc(), 60_000, &[]).lines().trim().lines() {
        let handle = item.split(' ').next().unwrap();
        let items = Items::of(&doc(), 60_000, &[]);
        let kind = items.find(handle).unwrap().kind;
        for f in changeable(kind) {
            let stage = Stage {
                doc: doc(),
                dur_ms: 60_000,
                ..Default::default()
            };
            let near = items.find(handle).unwrap();
            let value = match f {
                From => format!("{}", near.from as f32 / 1000.0 + 1.0),
                To => format!("{}", near.to as f32 / 1000.0 + 1.0),
                f => sample(*f).to_string(),
            };
            let edit = format!(
                r#"{{"kind":"change","id":"{handle}","{}":{value},"why":""}}"#,
                f.name()
            );
            assert_eq!(stage.edits(&edit).len(), 1, "{edit}");
        }
    }
}

#[test]
fn the_names_offered_are_names_the_editor_knows() {
    for p in PLACES {
        serde_json::from_value::<TextAnchor>(p.into()).unwrap();
    }
    for s in SIZES {
        serde_json::from_value::<TextSize>(s.into()).unwrap();
    }
    for s in STYLES {
        serde_json::from_value::<TextKind>(s.into()).unwrap();
    }
    for l in LAYOUTS {
        assert_eq!(crate::edit::ops::region::valid_layout(l), l);
    }
}
