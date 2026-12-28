use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use serde_json::{json, Value};

fn said(ops: Value) -> Vec<String> {
    let (mut w, _) = workspace();
    let r = run(
        tool("apply").unwrap(),
        &mut w,
        &json!({"why": "Test", "ops": ops}),
    );
    assert!(!r.text.contains("REFUSED"), "{}", r.text);
    empty(&w.draft)
}

#[test]
fn a_scene_with_nothing_on_it_is_named_with_the_empty_part() {
    let scene = json!({"do": "scene", "secs": 4, "at": 0});
    let sheet =
        |from: f32, to: f32| json!({"do": "graphic", "from": from, "to": to, "like": "big-number"});
    let all = said(json!([scene]));
    assert!(all[0].contains("from 30 to 34 s"), "{all:?}");
    let end = said(json!([scene, sheet(30.0, 32.5)]));
    assert!(end[0].contains("from 32.5 to 34 s"), "{end:?}");
    let gap = said(json!([scene, sheet(30.0, 31.0), sheet(32.0, 34.0)]));
    assert!(gap[0].contains("from 31 to 32 s"), "{gap:?}");
    assert!(said(json!([scene, sheet(30.0, 34.0)])).is_empty());
}
