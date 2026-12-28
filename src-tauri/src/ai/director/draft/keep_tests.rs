use super::*;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::fixture::workspace;
use crate::edit::ops::api::{apply, EditOp};
use serde_json::json;

fn op(v: serde_json::Value) -> EditOp {
    serde_json::from_value(v).unwrap()
}

fn step(w: &mut Workspace, why: &str, ops: Vec<EditOp>) {
    let acts = w.edit(ops).unwrap();
    w.push_step(why, acts);
}

fn planned() -> (Plan, EditDoc) {
    let (mut w, _) = workspace();
    let mine = EditOp::AddZoomFull {
        at_ms: 20_000,
        dur_ms: 2_000,
        scale: 2.0,
    };
    apply(&mut w.draft, mine);
    let start = w.draft.clone();
    let new_zoom =
        op(json!({"op": "add_zoom_full", "at_ms": 4_000, "dur_ms": 3_000, "scale": 2.0}));
    step(&mut w, "Closer to the first click", vec![new_zoom]);
    let calmer = op(json!({"op": "update_zoom", "id": "z1", "scale": 1.5}));
    step(&mut w, "A calmer zoom", vec![calmer]);
    let yours = op(json!({"op": "update_zoom", "id": "z0", "scale": 3.0}));
    step(&mut w, "Your zoom closer", vec![yours]);
    (w.plan(), start)
}

fn scales(doc: &EditDoc) -> Vec<(u32, f32)> {
    doc.zooms.iter().map(|z| (z.start_ms, z.scale)).collect()
}

#[test]
fn keeping_everything_gives_the_draft() {
    let (plan, mut doc) = planned();
    assert!(replay(&mut doc, &plan, &[]).is_empty());
    assert_eq!(scales(&doc), [(20_000, 3.0), (4_000, 1.5)]);
}

#[test]
fn a_step_that_is_off_takes_the_changes_to_its_block_with_it() {
    let (plan, mut doc) = planned();
    let lost = replay(&mut doc, &plan, &["s1".into()]);
    assert_eq!(scales(&doc), [(20_000, 3.0)]);
    assert!(lost.is_empty(), "switched off is not lost");
}

#[test]
fn a_block_the_user_added_meanwhile_is_never_mistaken_for_one_of_the_plan() {
    let (plan, mut doc) = planned();
    let theirs = EditOp::AddZoomFull {
        at_ms: 10_000,
        dur_ms: 1_000,
        scale: 4.0,
    };
    apply(&mut doc, theirs);
    assert_eq!(doc.zooms[1].id, "z1", "the id the plan used for its own");
    replay(&mut doc, &plan, &[]);
    assert_eq!(scales(&doc), [(20_000, 3.0), (10_000, 4.0), (4_000, 1.5)]);
}

#[test]
fn a_block_the_user_removed_meanwhile_is_reported_and_the_rest_still_lands() {
    let (plan, mut doc) = planned();
    apply(&mut doc, EditOp::RemoveZoom { id: "z0".into() });
    let lost = replay(&mut doc, &plan, &[]);
    assert_eq!(lost, ["Your zoom closer"]);
    assert_eq!(scales(&doc), [(4_000, 1.5)]);
}

fn add_zoom(at_ms: u32, scale: f32) -> EditOp {
    EditOp::AddZoomFull {
        at_ms,
        dur_ms: 2_000,
        scale,
    }
}

fn remove_look(id: &str) -> EditOp {
    EditOp::RemoveLook { id: id.into() }
}

// The first zoom of the plan has the id of the one it took away before.
#[test]
fn a_block_that_takes_over_the_name_of_a_removed_one_is_kept() {
    let (mut w, _) = workspace();
    for at in [2_000, 9_000] {
        apply(&mut w.draft, add_zoom(at, 1.8));
    }
    let mut doc = w.draft.clone();
    let gone = ["z0", "z1"].map(|id| EditOp::RemoveZoom { id: id.into() });
    step(&mut w, "Clear the zooms", gone.into());
    step(
        &mut w,
        "My own",
        vec![add_zoom(4_000, 2.2), add_zoom(12_000, 1.4)],
    );
    let calmer = op(json!({"op": "update_zoom", "id": "z0", "scale": 1.5}));
    step(&mut w, "Calmer", vec![calmer]);
    let plan = w.plan();
    assert_eq!(plan.steps[0].what, "2 removed");
    assert_eq!(plan.steps[1].blocks.len(), 2);
    let was = doc.clone();
    assert!(replay(&mut doc, &plan, &[]).is_empty());
    assert_eq!(scales(&doc), [(4_000, 1.5), (12_000, 1.4)]);
    let mut doc = was;
    assert!(replay(&mut doc, &plan, &["s1".into()]).is_empty());
    let kept = [(2_000, 1.8), (9_000, 1.8), (4_000, 1.5), (12_000, 1.4)];
    assert_eq!(scales(&doc), kept, "the user keeps theirs as well");
}

#[test]
fn one_block_of_a_mix_can_be_taken_out_again() {
    let (mut w, _) = workspace();
    let mut doc = w.draft.clone();
    let mix = crate::export::looks::catalog::catalog().mixes[0]
        .key
        .clone();
    let add = op(json!({"op": "add_mix", "mix": mix, "start_ms": 1_000, "end_ms": 5_000}));
    step(&mut w, "A mix", vec![add]);
    assert!(w.draft.looks.len() > 1, "{mix}");
    step(&mut w, "Without its first part", vec![remove_look("look0")]);
    replay(&mut doc, &w.plan(), &[]);
    let of = |d: &EditDoc| d.looks.iter().map(|k| k.look.clone()).collect::<Vec<_>>();
    assert_eq!(of(&doc), of(&w.draft));
}

// Taking a clip away takes video away, so it is not the split that is undone.
#[test]
fn video_that_went_with_a_clip_stays_away() {
    let (mut w, _) = workspace();
    let mut doc = w.draft.clone();
    for at in [5_000, 12_000] {
        step(&mut w, "Split", vec![EditOp::SplitAt { at_ms: at }]);
    }
    let gone = EditOp::RemoveClip { id: "cl2".into() };
    step(&mut w, "Without the end", vec![gone]);
    replay(&mut doc, &w.plan(), &[]);
    assert_eq!(doc.clips, w.draft.clips);
}

#[test]
fn clips_joined_again_leave_no_trace_in_the_plan() {
    let (mut w, _) = workspace();
    let mut doc = w.draft.clone();
    for at in [5_000, 12_000] {
        step(&mut w, "Split", vec![EditOp::SplitAt { at_ms: at }]);
    }
    let whole = op(json!({"op": "update_clip", "id": "cl1", "src_out_ms": 30_000}));
    let gone = EditOp::RemoveClip { id: "cl2".into() };
    step(&mut w, "One again", vec![gone, whole]);
    let plan = w.plan();
    assert!(!plan.steps.iter().any(|s| s.what.contains("removed")));
    replay(&mut doc, &plan, &[]);
    assert_eq!(doc.clips, w.draft.clips);
    assert_eq!(doc.clips.len(), 2);
}

fn on_a_scene(w: &mut Workspace, why: &str, from: u32) {
    let scene = EditOp::AddScene {
        at_ms: Some(0),
        ms: 3_000,
    };
    let look =
        op(json!({"op": "add_look", "look": "tilt", "start_ms": from, "end_ms": from + 3_000}));
    step(w, why, vec![scene, look]);
}

#[test]
fn without_one_scene_the_next_one_keeps_what_stands_on_it() {
    let (mut w, _) = workspace();
    let start = w.draft.clone();
    on_a_scene(&mut w, "First", 30_000);
    on_a_scene(&mut w, "Second", 33_000);
    let plan = w.plan();
    let left = |off: &[String]| {
        let mut doc = start.clone();
        let lost = replay(&mut doc, &plan, off);
        assert!(lost.is_empty(), "{lost:?}");
        let scenes = doc.clips.iter().filter(|c| doc.is_scene(c));
        let scenes: Vec<_> = scenes.map(|c| (c.src_in_ms, c.src_out_ms)).collect();
        let looks: Vec<_> = doc.looks.iter().map(|k| (k.start_ms, k.end_ms)).collect();
        assert_eq!(scenes, looks);
        scenes
    };
    assert_eq!(left(&[]), [(30_000, 33_000), (33_000, 36_000)]);
    assert_eq!(left(&["s1".into()]), [(30_000, 33_000)]);
    assert_eq!(left(&["s2".into()]), [(30_000, 33_000)]);
}

#[test]
fn a_step_whose_scene_is_off_is_named() {
    let (mut w, _) = workspace();
    let mut doc = w.draft.clone();
    on_a_scene(&mut w, "Opening", 30_000);
    let more = op(json!({"op": "add_look", "look": "tilt", "start_ms": 31_000, "end_ms": 32_000}));
    step(&mut w, "More on it", vec![more]);
    let lost = replay(&mut doc, &w.plan(), &["s1".into()]);
    assert_eq!(lost, ["More on it"]);
    assert!(doc.looks.is_empty());
}
