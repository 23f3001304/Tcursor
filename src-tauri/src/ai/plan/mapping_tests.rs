use super::*;
use crate::edit::model::ZoomTarget;
use crate::edit::ops::api::EditOp;

const CLIP: u32 = 20_000;

pub(crate) struct Stage {
    pub doc: EditDoc,
    pub dur_ms: u32,
    pub clicks: Vec<ClickAt>,
    pub asked: bool,
    pub sees: bool,
}

impl Default for Stage {
    fn default() -> Self {
        Stage {
            doc: EditDoc {
                clip_ms: CLIP,
                ..Default::default()
            },
            dur_ms: CLIP,
            clicks: vec![],
            asked: true,
            sees: true,
        }
    }
}

impl Stage {
    pub fn read(&self, raw: &str) -> Option<Plan> {
        let items = Items::of(&self.doc, self.dur_ms, &[]);
        read_plan(
            raw,
            &Reading {
                dur_ms: self.dur_ms,
                clicks: &self.clicks,
                doc: &self.doc,
                items: &items,
                asked: self.asked,
                sees: self.sees,
                gone: &[],
            },
        )
    }
    pub fn edits(&self, edits: &str) -> Vec<AiProposal> {
        let raw = format!(r#"{{"edits":[{edits}],"note":""}}"#);
        self.read(&raw).unwrap().proposals
    }
}

fn looking_over() -> Stage {
    Stage {
        asked: false,
        ..Default::default()
    }
}

#[test]
fn a_clean_plan_maps_to_ops_in_time_order() {
    let p = Stage::default().edits(
        r#"{"kind":"zoom","from":8,"to":9.5,"rect":[0.30,0.20,0.20,0.16],"why":"the settings open"},
           {"kind":"layout","from":12,"to":16,"layout":"presenter","why":"you turn to the camera"},
           {"kind":"trim","from":1.2,"to":20,"why":"dead air before you start"}"#,
    );
    let got: Vec<_> = p.iter().map(|x| (x.id.as_str(), x.kind)).collect();
    assert_eq!(
        got,
        [
            ("p0", ProposalKind::Trim),
            ("p1", ProposalKind::Zoom),
            ("p2", ProposalKind::Layout)
        ]
    );
    assert_eq!((p[1].at_ms, p[1].dur_ms), (8_000, 1_500));
    assert_eq!(p[1].rect, Some([0.30, 0.20, 0.20, 0.16]));
    assert!(matches!(&p[1].ops[1],
        EditOp::UpdateZoom { id, target: Some(ZoomTarget::Fixed { x, y }), .. }
        if id == NEW_ID && (*x - 0.40).abs() < 1e-4 && (*y - 0.28).abs() < 1e-4));
}

#[test]
fn one_unparseable_item_is_dropped_and_its_siblings_survive() {
    let p = Stage::default().edits(
        r#"{"kind":"zoom","from":"three","to":5,"why":"bad types"},
           {"kind":"add_music","from":1,"to":3,"why":"vibes"},
           {"kind":"zoom","from":6,"to":7.2,"why":"good one"}"#,
    );
    assert_eq!(p.len(), 1, "per item, not per run: {p:?}");
    assert_eq!(p[0].why, "good one");
}

#[test]
fn an_answer_without_a_plan_in_it_is_unreadable_and_an_empty_plan_is_not() {
    let s = Stage::default();
    assert!(s.read("I could not find anything to edit.").is_none());
    assert!(s.read("").is_none());
    assert!(s.read(r#"{"edits":"none"}"#).is_none());
    let empty = s.read(r#"{"edits":[]}"#).unwrap();
    assert!(empty.proposals.is_empty() && empty.note.is_none());
}

#[test]
fn a_fenced_reply_with_a_brace_inside_a_string_still_parses() {
    let raw = "```json\n{\"edits\":[{\"kind\":\"zoom\",\"from\":0.5,\"to\":1.5,\"why\":\"a stretch } here\"}]}\n```";
    let p = Stage::default().read(raw).unwrap().proposals;
    assert!(p[0].why.contains('}'));
}

#[test]
fn the_note_is_one_short_line_and_an_empty_one_is_none() {
    let note = |n: &str| {
        let raw = format!(r#"{{"edits":[],"note":"{n}"}}"#);
        Stage::default().read(&raw).unwrap().note
    };
    assert_eq!(note("  "), None);
    assert_eq!(
        note(" There is no typing\\nto speed up. ").as_deref(),
        Some("There is no typing to speed up.")
    );
    assert!(note(&"word ".repeat(90)).unwrap().chars().count() <= NOTE_MAX);
}

#[test]
fn when_everything_it_suggested_was_dropped_the_note_says_so() {
    let raw = r#"{"edits":[{"kind":"zoom","from":90,"to":95,"why":"late"}],"note":"Added a zoom"}"#;
    let plan = Stage::default().read(raw).unwrap();
    assert!(plan.proposals.is_empty());
    assert!(plan.note.unwrap().contains("does not fit"));
}

#[test]
fn looking_over_the_recording_never_touches_or_adds_what_only_the_user_can_ask_for() {
    let mut s = looking_over();
    let zoom = EditOp::AddZoom {
        at_ms: 1_000,
        dur_ms: 2_000,
    };
    crate::edit::ops::api::apply(&mut s.doc, zoom);
    let all = r#"{"kind":"remove","id":"z1","why":""},
        {"kind":"change","id":"z1","scale":3,"why":""},
        {"kind":"text","from":1,"to":3,"style":"title","words":"Hi","why":""},
        {"kind":"cut","from":5,"to":9,"why":"nothing happens"}"#;
    let kinds: Vec<_> = s.edits(all).iter().map(|p| p.kind).collect();
    assert_eq!(kinds, [ProposalKind::Cut]);
    s.asked = true;
    assert_eq!(s.edits(all).len(), 3, "a change of a removed zoom goes too");
}

#[test]
fn a_rambling_why_is_trimmed_to_one_line() {
    let long = "word ".repeat(80);
    let p = Stage::default().edits(&format!(
        r#"{{"kind":"zoom","from":1,"to":2,"why":"{long}"}}"#
    ));
    assert!(p[0].why.chars().count() <= WHY_MAX && !p[0].why.contains('\n'));
}

#[test]
fn overlapping_zooms_keep_the_earlier_one() {
    let p = Stage::default().edits(
        r#"{"kind":"zoom","from":1,"to":3,"why":"first"},
           {"kind":"zoom","from":2,"to":4,"why":"overlaps"},
           {"kind":"zoom","from":6,"to":7,"why":"clear"}"#,
    );
    let at: Vec<_> = p.iter().map(|x| x.at_ms).collect();
    assert_eq!(at, [1_000, 6_000]);
}

#[test]
fn texts_and_masks_may_share_a_moment_but_the_same_one_twice_is_once() {
    let p = Stage::default().edits(
        r#"{"kind":"text","from":0,"to":3,"style":"title","words":"One","why":""},
           {"kind":"text","from":0,"to":3,"style":"callout","words":"Two","why":""},
           {"kind":"text","from":0,"to":3,"style":"title","words":"One","why":""},
           {"kind":"blur","from":1,"to":3,"rect":[0.1,0.1,0.2,0.2],"why":""},
           {"kind":"blur","from":1,"to":3,"rect":[0.6,0.6,0.2,0.2],"why":""}"#,
    );
    assert_eq!(p.len(), 4, "{p:?}");
}

#[test]
fn a_box_nobody_saw_counts_only_around_a_click() {
    let mut s = Stage {
        sees: false,
        clicks: vec![ClickAt {
            t_ms: 5_000,
            x: 0.5,
            y: 0.5,
        }],
        ..Default::default()
    };
    let blur = |rect: &str, from: u32| {
        format!(
            r#"{{"kind":"blur","from":{from},"to":{},"rect":{rect},"why":""}}"#,
            from + 2
        )
    };
    assert_eq!(s.edits(&blur("[0.4,0.4,0.2,0.2]", 4)).len(), 1);
    assert!(s.edits(&blur("[0.1,0.1,0.2,0.2]", 4)).is_empty());
    assert!(s.edits(&blur("[0.4,0.4,0.2,0.2]", 12)).is_empty());
    s.sees = true;
    assert_eq!(s.edits(&blur("[0.1,0.1,0.2,0.2]", 12)).len(), 1);
}

#[test]
fn a_box_around_nearly_everything_is_no_proof_that_the_model_knows_the_place() {
    let hide = r#"{"kind":"blur","from":5,"to":8,"rect":[0,0,1,1],"why":""}"#;
    let mut s = Stage {
        sees: false,
        clicks: vec![ClickAt {
            t_ms: 6_000,
            x: 0.5,
            y: 0.5,
        }],
        ..Default::default()
    };
    assert!(s.edits(hide).is_empty());
    s.sees = true;
    assert_eq!(
        s.edits(hide).len(),
        1,
        "it saw the screen and meant all of it"
    );
}
