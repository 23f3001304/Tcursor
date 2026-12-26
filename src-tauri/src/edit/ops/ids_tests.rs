use super::*;
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::ops::effects::next_effect_id;
use crate::edit::ops::timeops::{next_cut_id, next_speed_id};

const SHARED: &str = r#"{"version":2,"clip_ms":20000,"trim":{"in_ms":0,"out_ms":20000},
    "cuts":[{"id":"c0","start_ms":1000,"end_ms":2000},{"id":"c1","start_ms":8000,"end_ms":9000}],
    "captions":[
        {"id":"c0","start_ms":3000,"end_ms":4000,"text":"one"},
        {"id":"c1","start_ms":4000,"end_ms":5000,"text":"two"},
        {"id":"c7","start_ms":5000,"end_ms":6000,"text":"three"}]}"#;

fn load(name: &str, json: &str) -> EditDoc {
    let path = std::env::temp_dir().join(format!("tcursor_ids_{name}.json"));
    std::fs::write(&path, json).unwrap();
    let doc = EditDoc::load(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    doc
}

fn captions(doc: &EditDoc) -> Vec<(&str, &str)> {
    doc.captions
        .iter()
        .map(|c| (c.id.as_str(), c.text.as_str()))
        .collect()
}

fn run(doc: &mut EditDoc, op: &str) {
    apply(doc, serde_json::from_str::<EditOp>(op).unwrap());
}

#[test]
fn every_kind_of_item_has_a_prefix_of_its_own() {
    let doc = EditDoc::default();
    let ids = [
        next_zoom_id(&doc),
        next_layout_id(&doc),
        next_cam_id(&doc),
        next_caption_id(&doc),
        next_text_id(&doc),
        next_clip_id(&doc),
        next_effect_id(&doc),
        next_cut_id(&doc),
        next_speed_id(&doc),
    ];
    let distinct: HashSet<&String> = ids.iter().collect();
    assert_eq!(distinct.len(), ids.len(), "{ids:?}");
}

#[test]
fn a_saved_caption_that_shares_an_id_is_renamed_and_nothing_else_changes() {
    let doc = load("shared", SHARED);
    assert_eq!(
        captions(&doc),
        vec![("cap3", "one"), ("cap4", "two"), ("c7", "three")]
    );
    let mut before: EditDoc = serde_json::from_str(SHARED).unwrap();
    before.captions[0].id = "cap3".into();
    before.captions[1].id = "cap4".into();
    assert_eq!(doc, before);
    assert_eq!(
        doc,
        load("shared_again", SHARED),
        "the same names each time"
    );
    let saved = serde_json::to_string(&doc).unwrap();
    assert_eq!(doc, load("shared_saved", &saved), "and they stay put");
}

#[test]
fn removing_or_updating_a_cut_or_a_caption_touches_only_that_one() {
    let mut doc = load("touch", SHARED);
    run(&mut doc, r#"{"op":"remove_cut","id":"c0"}"#);
    assert_eq!((doc.cuts.len(), doc.captions.len()), (1, 3));
    run(&mut doc, r#"{"op":"remove_caption","id":"cap3"}"#);
    assert_eq!((doc.cuts.len(), doc.captions.len()), (1, 2));

    run(
        &mut doc,
        r#"{"op":"update_caption","id":"c1","text":"wrong"}"#,
    );
    run(&mut doc, r#"{"op":"remove_caption","id":"c1"}"#);
    assert_eq!(captions(&doc), vec![("cap4", "two"), ("c7", "three")]);
    run(
        &mut doc,
        r#"{"op":"update_caption","id":"cap4","text":"right"}"#,
    );
    run(&mut doc, r#"{"op":"update_cut","id":"c1","end_ms":9500}"#);
    assert_eq!(captions(&doc)[0], ("cap4", "right"));
    assert_eq!((doc.cuts[0].start_ms, doc.cuts[0].end_ms), (8000, 9500));
}

#[test]
fn a_new_cut_steps_past_captions_that_still_hold_cut_like_ids() {
    let mut doc = load(
        "legacy",
        r#"{"version":2,"clip_ms":20000,"captions":[
            {"id":"c0","start_ms":3000,"end_ms":4000,"text":"one"},
            {"id":"c1","start_ms":4000,"end_ms":5000,"text":"two"}]}"#,
    );
    assert_eq!(captions(&doc), vec![("c0", "one"), ("c1", "two")]);
    run(
        &mut doc,
        r#"{"op":"add_cuts","spans":[[1000,2000],[8000,9000]]}"#,
    );
    let cuts: Vec<&str> = doc.cuts.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(cuts, vec!["c2", "c3"]);
}

#[test]
fn captions_made_by_adding_splitting_or_replacing_never_share_an_id() {
    let mut doc = load("made", SHARED);
    run(
        &mut doc,
        r#"{"op":"add_caption","start_ms":10000,"end_ms":11000,"text":"new here"}"#,
    );
    run(
        &mut doc,
        r#"{"op":"split_caption","id":"cap5","at_ms":10500}"#,
    );
    let ids: Vec<&str> = doc.captions.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["cap3", "cap4", "c7", "cap5", "cap6"]);
    run(&mut doc, r#"{"op":"merge_captions","id":"cap5"}"#);
    assert_eq!(doc.captions.last().unwrap().id, "cap5");
    run(
        &mut doc,
        r#"{"op":"set_captions","captions":[
            {"id":"c1","start_ms":0,"end_ms":500,"text":"a"},
            {"id":"cap0","start_ms":600,"end_ms":900,"text":"b"},
            {"id":"cap0","start_ms":1000,"end_ms":1300,"text":"c"}]}"#,
    );
    assert_eq!(
        captions(&doc),
        vec![("cap1", "a"), ("cap0", "b"), ("cap2", "c")]
    );
}
