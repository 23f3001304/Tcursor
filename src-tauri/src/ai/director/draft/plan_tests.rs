use super::*;
use crate::ai::director::fixture::workspace;

fn zoom(at_ms: u32) -> EditOp {
    EditOp::AddZoomFull {
        at_ms,
        dur_ms: 2_000,
        scale: 2.0,
    }
}

fn cut(start_ms: u32, end_ms: u32) -> EditOp {
    EditOp::AddCut { start_ms, end_ms }
}

fn text() -> Vec<EditOp> {
    let change = serde_json::json!({"op": "update_text", "id": NEW_ID, "text": "Hello"});
    vec![
        EditOp::AddText {
            at_ms: 1_000,
            dur_ms: 3_000,
            kind: Default::default(),
            layer: None,
        },
        serde_json::from_value(change).unwrap(),
    ]
}

#[test]
fn an_op_about_the_new_block_finds_it_and_the_step_knows_what_it_made() {
    let (mut w, _) = workspace();
    let acts = w.edit(text()).unwrap();
    assert_eq!(w.draft.texts[0].text, "Hello");
    assert_eq!(acts[0].made, ["t0"]);
    assert_eq!(id_of(&acts[1].op).as_deref(), Some("t0"));
    w.push_step("Say hello", acts);
    let plan = w.plan();
    assert_eq!(plan.steps[0].what, "1 text");
    assert_eq!(plan.steps[0].at_ms, 1_000);
    assert_eq!(plan.steps[0].blocks[0].name, "Hello");
    assert!(w.take.doc.texts.is_empty(), "the recording's own edit");
}

#[test]
fn what_leaves_the_draft_as_it_was_is_not_an_edit() {
    let (mut w, _) = workspace();
    let gone = EditOp::RemoveZoom { id: "z9".into() };
    assert_eq!(w.edit(vec![gone]), None);
}

#[test]
fn a_block_that_was_taken_away_again_leaves_the_plan() {
    let (mut w, _) = workspace();
    for (why, op) in [
        ("One", zoom(1_000)),
        ("Two", zoom(8_000)),
        ("Back", EditOp::RemoveZoom { id: "z0".into() }),
    ] {
        let acts = w.edit(vec![op]).unwrap();
        w.push_step(why, acts);
    }
    let whys: Vec<String> = w.plan().steps.into_iter().map(|s| s.why).collect();
    assert_eq!(whys, ["Two"]);
}

#[test]
fn cuts_that_melt_together_both_stay_in_the_plan() {
    let (mut w, _) = workspace();
    for (why, op) in [("One", cut(1_000, 3_000)), ("Two", cut(500, 2_000))] {
        let acts = w.edit(vec![op]).unwrap();
        w.push_step(why, acts);
    }
    assert_eq!(w.draft.cuts.len(), 1);
    assert_eq!(w.plan().steps.len(), 2);
}

#[test]
fn a_plan_reads_back_as_it_was_written() {
    let (mut w, _) = workspace();
    let acts = w.edit(text()).unwrap();
    w.push_step("Say hello", acts);
    let plan = w.plan();
    let back: Plan = serde_json::from_str(&serde_json::to_string(&plan).unwrap()).unwrap();
    assert_eq!(back.steps[0].acts, plan.steps[0].acts);
    assert_eq!(back.steps[0].why, "Say hello");
}
