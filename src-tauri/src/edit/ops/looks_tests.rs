use super::*;
use crate::edit::ops::api::apply;
use crate::export::looks::catalog::{Entry, Kind, Setting};
use serde_json::json;

fn doc() -> EditDoc {
    EditDoc {
        clip_ms: 20_000,
        ..EditDoc::default()
    }
}

fn run(doc: &mut EditDoc, op: serde_json::Value) {
    apply(doc, serde_json::from_value(op).unwrap());
}

fn add_at(doc: &mut EditDoc, look: &str, start_ms: u32, end_ms: u32) {
    run(
        doc,
        json!({"op":"add_look","look":look,"start_ms":start_ms,"end_ms":end_ms}),
    );
}

fn setting(kind: Kind) -> (&'static Entry, &'static Setting) {
    crate::export::looks::catalog::catalog()
        .looks
        .iter()
        .find_map(|e| e.set.iter().find(|s| s.kind == kind).map(|s| (e, s)))
        .unwrap()
}

fn rows(doc: &EditDoc) -> Vec<u32> {
    doc.looks.iter().map(|k| k.layer).collect()
}

#[test]
fn a_new_look_has_its_own_id_and_the_usual_strength() {
    let mut d = doc();
    add_at(&mut d, "tilt", 1000, 5000);
    add_at(&mut d, "tilt", 6000, 99_000);
    let ids: Vec<&str> = d.looks.iter().map(|k| k.id.as_str()).collect();
    assert_eq!(ids, ["look0", "look1"]);
    assert_eq!(d.looks[0].strength, DEFAULT_STRENGTH);
    assert_eq!((d.looks[1].start_ms, d.looks[1].end_ms), (6000, 20_000));
}

#[test]
fn an_id_is_not_used_twice() {
    let mut d = doc();
    for at in [0, 1000, 2000] {
        add_at(&mut d, "tilt", at, at + 500);
    }
    run(&mut d, json!({"op":"remove_look","id":"look1"}));
    add_at(&mut d, "tilt", 4000, 5000);
    assert_eq!(d.looks.last().unwrap().id, "look3");
    run(&mut d, json!({"op":"clear_looks"}));
    assert!(d.looks.is_empty());
}

#[test]
fn an_unknown_look_or_one_without_length_is_not_added() {
    let mut d = doc();
    add_at(&mut d, "from-the-future", 0, 1000);
    add_at(&mut d, "tilt", 3000, 3000);
    add_at(&mut d, "tilt", 25_000, 30_000);
    assert!(d.looks.is_empty());
}

#[test]
fn looks_and_the_older_effects_share_the_rows() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op":"add_effect","kind":"blur","start_ms":0,"end_ms":4000}),
    );
    add_at(&mut d, "tilt", 1000, 5000);
    add_at(&mut d, "circle", 4500, 6000);
    run(
        &mut d,
        json!({"op":"add_effect","kind":"spotlight","start_ms":1000,"end_ms":2000}),
    );
    assert_eq!(rows(&d), [1, 0]);
    assert_eq!(d.effects[1].layer, 2);
}

#[test]
fn one_for_the_whole_video_takes_no_row() {
    let mut d = doc();
    let whole = json!({"op":"add_look","look":"confetti","start_ms":0,"end_ms":0,"whole":true});
    run(&mut d, whole);
    add_at(&mut d, "tilt", 0, 4000);
    assert!(d.looks[0].whole);
    assert_eq!(rows(&d), [0, 0]);
}

#[test]
fn times_stay_in_the_recording_and_in_order() {
    let mut d = doc();
    add_at(&mut d, "tilt", 1000, 5000);
    run(
        &mut d,
        json!({"op":"update_look","id":"look0","end_ms":90_000}),
    );
    assert_eq!(d.looks[0].end_ms, 20_000);
    run(
        &mut d,
        json!({"op":"update_look","id":"look0","end_ms":500}),
    );
    assert_eq!((d.looks[0].start_ms, d.looks[0].end_ms), (500, 500));
}

#[test]
fn strength_stays_between_nothing_and_full() {
    let mut d = doc();
    add_at(&mut d, "tilt", 0, 5000);
    for (given, kept) in [(3.0, 1.0), (-1.0, 0.0), (0.4, 0.4)] {
        run(
            &mut d,
            json!({"op":"update_look","id":"look0","strength":given}),
        );
        assert_eq!(d.looks[0].strength, kept);
    }
    let bad = LookChange {
        strength: Some(f32::NAN),
        ..LookChange::default()
    };
    change(&mut d.looks[0], bad, 20_000);
    assert_eq!(d.looks[0].strength, 0.4);
}

#[test]
fn a_setting_is_kept_only_while_it_differs_from_the_catalogue() {
    let (e, s) = setting(Kind::Amount);
    let mut d = doc();
    add_at(&mut d, &e.key, 0, 5000);
    let mut set = |v: serde_json::Value| {
        run(
            &mut d,
            json!({"op":"update_look","id":"look0","set":{ s.key.as_str(): v }}),
        );
        d.looks[0].set.get(&s.key).cloned()
    };
    assert_eq!(set(json!(0.123)), Some(LookValue::Amount(0.123)));
    assert_eq!(set(json!(7)), Some(LookValue::Amount(0.123)));
    assert_eq!(set(json!("words")), Some(LookValue::Amount(0.123)));
    assert_eq!(set(serde_json::to_value(&s.first).unwrap()), None);
    set(json!(0.5));
    assert_eq!(set(json!(null)), None);
}

#[test]
fn a_choice_or_a_setting_nobody_knows_is_left_out() {
    let (e, s) = setting(Kind::Pick);
    let mut d = doc();
    add_at(&mut d, &e.key, 0, 5000);
    let set = json!({ s.key.as_str(): "no such choice", "no such setting": 1 });
    run(&mut d, json!({"op":"update_look","id":"look0","set":set}));
    assert!(d.looks[0].set.is_empty());
}

#[test]
fn another_look_keeps_the_settings_both_have() {
    let mut d = doc();
    let set = json!({"set":"your-colour","colour":"#102030"});
    run(
        &mut d,
        json!({"op":"add_look","look":"confetti","start_ms":0,"end_ms":0,"whole":true,"set":set}),
    );
    assert_eq!(d.looks[0].set.len(), 2);
    run(
        &mut d,
        json!({"op":"update_look","id":"look0","look":"no such look"}),
    );
    assert_eq!(d.looks[0].look, "confetti");
    run(
        &mut d,
        json!({"op":"update_look","id":"look0","look":"tilt"}),
    );
    assert_eq!(d.looks[0].look, "tilt");
    assert!(d.looks[0].set.is_empty());
}

#[test]
fn a_box_is_kept_inside_the_picture_and_null_takes_it_away() {
    let mut d = doc();
    let op =
        json!({"op":"add_look","look":"circle","start_ms":0,"end_ms":900,"rect":[0.9,0.9,0.4,0.4]});
    run(&mut d, op);
    assert_eq!(d.looks[0].rect, Some([0.6, 0.6, 0.4, 0.4]));
    run(
        &mut d,
        json!({"op":"update_look","id":"look0","strength":0.5}),
    );
    assert!(d.looks[0].rect.is_some());
    run(&mut d, json!({"op":"update_look","id":"look0","rect":null}));
    assert_eq!(d.looks[0].rect, None);
}

#[test]
fn there_are_at_most_seven_parts_and_four_moments() {
    let mut d = doc();
    add_at(&mut d, "layers", 0, 5000);
    let parts = vec![[0.1, 0.1, 0.2, 0.2]; 9];
    let stills = [1, 2, 99_000, 4, 5];
    run(
        &mut d,
        json!({"op":"update_look","id":"look0","parts":parts,"stills":stills}),
    );
    assert_eq!(d.looks[0].parts.len(), MAX_PARTS);
    assert_eq!(d.looks[0].stills, [1, 2, 20_000, 4]);
}

#[test]
fn a_mix_adds_every_part_and_a_change_over_stays_short() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op":"add_mix","mix":"golden","start_ms":2000,"end_ms":9000}),
    );
    let parts = &mix("golden").unwrap().parts;
    let keys: Vec<&str> = d.looks.iter().map(|k| k.look.as_str()).collect();
    assert_eq!(
        keys,
        parts.iter().map(|q| q.look.as_str()).collect::<Vec<_>>()
    );
    assert!(d
        .looks
        .iter()
        .all(|k| (k.start_ms, k.end_ms) == (2000, 9000)));
    d.looks.clear();
    run(
        &mut d,
        json!({"op":"add_mix","mix":"theatre","start_ms":0,"end_ms":15_000}),
    );
    let place = |k: &Look| entry(&k.look).unwrap().place;
    let cut = d.looks.iter().find(|k| place(k) == Place::Cut).unwrap();
    assert_eq!(cut.end_ms, (entry(&cut.look).unwrap().secs * 1000.0) as u32);
    run(
        &mut d,
        json!({"op":"add_mix","mix":"no such mix","start_ms":0,"end_ms":900}),
    );
    assert!(d.looks.len() < 7);
}

#[test]
fn a_copy_keeps_the_settings_and_gets_its_own_id() {
    let mut d = doc();
    let op = json!({"op":"add_look","look":"tilt","start_ms":1000,"end_ms":3000,"strength":0.9});
    run(&mut d, op);
    let items = json!([{"id":"look0","start_ms":19_000,"layer":2}]);
    run(&mut d, json!({"op":"duplicate","items":items}));
    let k = &d.looks[1];
    assert_eq!((k.id.as_str(), k.strength, k.layer), ("look1", 0.9, 2));
    assert_eq!((k.start_ms, k.end_ms), (19_000, 20_000));
}

#[test]
fn a_change_is_read_and_written_the_same_way() {
    for op in [
        json!({"op":"add_look","look":"tilt","start_ms":0,"end_ms":9,"whole":true}),
        json!({"op":"update_look","id":"look0","look":"cloth","rect":null}),
        json!({"op":"update_look","id":"look0","set":{"from":null}}),
    ] {
        let read: EditOp = serde_json::from_value(op.clone()).unwrap();
        assert_eq!(serde_json::to_value(&read).unwrap(), op);
    }
}
