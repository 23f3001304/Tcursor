use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use serde_json::{json, Value};

fn said(ops: Value) -> Vec<String> {
    let (mut w, _) = workspace();
    let args = json!({"why": "Test", "ops": ops});
    let r = run(tool("apply").unwrap(), &mut w, &args);
    assert!(!r.text.contains("REFUSED"), "{}", r.text);
    window_only(&w.draft, &w.clock())
}

#[test]
fn a_film_in_which_the_window_only_stands_there_is_named_and_a_plain_recording_is_not() {
    let scene = json!({"do": "scene", "secs": 4, "at": 0});
    let zoom = |from: u32, to: u32| json!({"do": "zoom", "from": from, "to": to, "on": [0.4, 0.4, 0.2, 0.2]});
    assert!(
        said(json!([zoom(2, 6)])).is_empty(),
        "nobody asked for a film"
    );
    let dull = said(json!([scene, zoom(2, 6)]));
    assert!(dull[0].contains("For 26 of 34 s"), "{dull:?}");
    let full = json!([scene, zoom(2, 9), zoom(9, 16), zoom(18, 26)]);
    assert!(said(full).is_empty());
}

#[test]
fn time_that_is_cut_out_and_blocks_over_each_other_count_once() {
    let scene = json!({"do": "scene", "secs": 4, "at": 0});
    let cut = json!({"do": "cut", "from": 10, "to": 28});
    let all = |a: Value| said(json!([scene, cut, a]));
    let over = json!({"do": "graphic", "from": 1, "to": 9, "like": "bars"});
    assert!(all(over).is_empty());
    let short = json!({"do": "zoom", "from": 3, "to": 6, "on": [0.4, 0.4, 0.2, 0.2]});
    let found = all(short);
    assert!(found[0].contains("For 9 of 16 s"), "{found:?}");
}
