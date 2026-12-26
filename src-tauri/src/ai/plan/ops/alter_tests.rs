use super::*;
use crate::ai::context::items::tests::doc;
use crate::ai::plan::mapping::tests::Stage;
use crate::ai::plan::schema::{AiProposal, ProposalKind};
use crate::edit::ops::api::{apply, EditOp};

fn stage() -> Stage {
    Stage {
        doc: doc(),
        dur_ms: 60_000,
        ..Default::default()
    }
}
fn change(rest: &str) -> Vec<AiProposal> {
    stage().edits(&format!(r#"{{"kind":"change",{rest},"why":""}}"#))
}
fn after(p: &[AiProposal]) -> EditDoc {
    let mut d = doc();
    for op in p.iter().flat_map(|p| p.ops.clone()) {
        apply(&mut d, op);
    }
    d
}

#[test]
fn removing_goes_by_handle_and_an_invented_handle_removes_nothing() {
    let s = stage();
    let p = s.edits(
        r#"{"kind":"remove","id":"z2","why":""},{"kind":"remove","id":"b1","why":""},
           {"kind":"remove","id":"z9","why":""},{"kind":"remove","id":"z2","why":""},
           {"kind":"remove","why":""}"#,
    );
    let ops: Vec<_> = p.iter().map(|p| p.ops[0].clone()).collect();
    let zoom = EditOp::RemoveZoom { id: "z0".into() };
    let blur = EditOp::RemoveEffect { id: "e0".into() };
    assert_eq!(ops, [zoom, blur]);
    assert_eq!((p[0].at_ms, p[0].dur_ms), (20_000, 3_000));
}

#[test]
fn all_of_a_sort_in_a_stretch_go_or_change_one_by_one() {
    let handles =
        |edit: &str| -> Vec<u32> { stage().edits(edit).iter().map(|p| p.at_ms).collect() };
    let gone = |what: &str, after: f32, before: f32| {
        handles(&format!(
            r#"{{"kind":"remove_all","what":"{what}","after":{after},"before":{before},"why":""}}"#
        ))
    };
    assert_eq!(gone("zoom", 10.0, 60.0), [20_000]);
    assert_eq!(gone("zoom", 0.0, 60.0), [4_000, 20_000]);
    assert_eq!(gone("zoom", 0.0, 4.0), [0u32; 0]);
    assert_eq!(gone("zoom", 4.0, 0.0), [4_000, 20_000], "0 is no end");
    assert_eq!(gone("everything", 0.0, 60.0).len(), 7);
    let p = stage()
        .edits(r#"{"kind":"change_all","what":"zoom","after":0,"before":60,"scale":1.5,"why":""}"#);
    assert_eq!(p.len(), 2);
    assert!(after(&p).zooms.iter().all(|z| z.scale == 1.5));
}

#[test]
fn every_kind_of_item_can_be_taken_out() {
    let all = ["z1", "z2", "t1", "b1", "p1", "s1", "c1"]
        .map(|h| format!(r#"{{"kind":"remove","id":"{h}","why":""}}"#))
        .join(",");
    let d = after(&stage().edits(&all));
    let left = [
        d.zooms.len(),
        d.texts.len(),
        d.effects.len(),
        d.speed.len(),
        d.cuts.len(),
    ];
    assert_eq!(left, [0; 5]);
    let mut s = stage();
    s.doc.trim.in_ms = 2_000;
    let p = s.edits(r#"{"kind":"remove","id":"trim","why":""}"#);
    let whole = EditOp::SetTrim {
        in_ms: 0,
        out_ms: 0,
    };
    assert_eq!(p[0].ops, [whole]);
}

#[test]
fn a_slower_zoom_glides_longer_both_ways_and_nothing_else_moves() {
    let p = change(r#""id":"z1","glide":0.7"#);
    assert_eq!(p[0].kind, ProposalKind::Change);
    assert_eq!((p[0].at_ms, p[0].dur_ms), (4_000, 3_000));
    let d = after(&p);
    let z = d.zooms.iter().find(|z| z.id == "z1").unwrap();
    assert_eq!((z.zoom_in_ms, z.zoom_out_ms), (700, 900));
    assert_eq!((z.start_ms, z.end_ms, z.scale), (4_000, 7_000, 2.0));
}

#[test]
fn values_the_model_only_repeats_are_no_change() {
    assert!(change(r#""id":"z1","from":4,"to":7,"scale":2,"glide":0.35"#).is_empty());
    assert!(change(r#""id":"b1","strength":15"#).is_empty());
    assert!(change(r#""id":"t1","words":"Your title","size":"l""#).is_empty());
    let p = change(r#""id":"z1","from":4,"to":7,"scale":3"#);
    assert!(matches!(&p[0].ops[0],
        EditOp::UpdateZoom { start_ms: None, end_ms: None, scale: Some(s), .. } if *s == 3.0));
}

#[test]
fn a_change_takes_only_what_that_kind_of_item_has() {
    assert!(change(r#""id":"c1","scale":3,"factor":4,"words":"x""#).is_empty());
    assert!(change(r#""id":"s1","strength":50"#).is_empty());
    let d = after(&change(r#""id":"s1","factor":100"#));
    assert_eq!(d.speed[0].factor, 8.0);
    let d = after(&change(r#""id":"z1","scale":50"#));
    assert_eq!(d.zooms[1].scale, ASKED_MAX_SCALE);
}

#[test]
fn moving_stops_at_the_neighbour_and_keeps_the_length_when_only_the_start_is_given() {
    let d = after(&change(r#""id":"z1","from":18,"to":22"#));
    assert_eq!((d.zooms[1].start_ms, d.zooms[1].end_ms), (18_000, 20_000));
    let d = after(&change(r#""id":"z1","from":30"#));
    assert_eq!((d.zooms[1].start_ms, d.zooms[1].end_ms), (30_000, 33_000));
    let d = after(&change(r#""id":"z1","from":2"#));
    assert_eq!((d.zooms[1].start_ms, d.zooms[1].end_ms), (2_000, 7_000));
    assert!(change(r#""id":"z1","from":20,"to":23"#).is_empty(), "taken");
    assert!(
        change(r#""id":"z1","from":90,"to":95"#).is_empty(),
        "past the end"
    );
}

#[test]
fn a_text_can_say_something_else_and_grow() {
    let d = after(&change(r#""id":"t1","words":"Hello","size":"xl","to":5"#));
    let t = &d.texts[0];
    assert_eq!((t.text.as_str(), t.end_ms), ("Hello", 5_000));
    assert_eq!(t.size, crate::edit::text::TextSize::Xl);
    assert!(change(r#""id":"t1","words":"  ""#).is_empty());
}

#[test]
fn a_mask_can_move_and_get_stronger() {
    let p = change(r#""id":"b1","rect":[0.1,0.1,0.2,0.2],"strength":100"#);
    assert_eq!(p[0].rect, Some([0.1, 0.1, 0.2, 0.2]));
    let d = after(&p);
    assert_eq!(d.effects[0].rect, Some([0.1, 0.1, 0.2, 0.2]));
    assert_eq!(d.effects[0].strength, Some(0.12));
}

#[test]
fn a_picked_caption_can_be_put_right() {
    let mut s = stage();
    s.doc.captions = vec![crate::edit::captions::Caption {
        id: "c7".into(),
        start_ms: 1_000,
        end_ms: 2_000,
        text: "helo".into(),
        words: vec![],
    }];
    let items = crate::ai::context::items::Items::of(&s.doc, 60_000, &["caption:c7".into()]);
    let r = Reading {
        dur_ms: 60_000,
        clicks: &[],
        doc: &s.doc,
        items: &items,
        asked: true,
        sees: false,
        gone: &[],
    };
    let raw = r#"{"edits":[{"kind":"change","id":"a1","words":"hello","why":""}]}"#;
    let p = crate::ai::plan::mapping::read_plan(raw, &r)
        .unwrap()
        .proposals;
    assert!(matches!(&p[0].ops[0],
        EditOp::UpdateCaption { id, text: Some(t), start_ms: None, .. } if id == "c7" && t == "hello"));
}
