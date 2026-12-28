use super::super::{run, tool, ALONE};
use super::*;
use crate::ai::director::fixture::workspace;
use serde_json::json;

#[test]
fn steps_that_cannot_be_played_are_told_before_anybody_is_asked() {
    let (mut w, _) = workspace();
    let mut film = |steps| {
        let given = json!({"at": "https://rowan.test", "show": "how it starts", "steps": steps});
        let r = run(tool("shoot").unwrap(), &mut w, &given);
        assert!(r.error);
        r.text
    };
    let away = film(json!([{"do": "open", "text": "https://elsewhere.test"}]));
    assert!(away.contains("leads away"), "{away}");
    let card = film(json!([{"do": "type", "on": "Card", "text": "4111 1111 1111 1111"}]));
    assert!(card.contains("never types"), "{card}");
    let odd = film(json!([{"do": "run", "text": "cmd"}]));
    assert!(odd.contains("\"steps\" must be"), "{odd}");
}

#[test]
fn a_script_that_wants_out_is_not_even_shown_to_the_user() {
    let (mut w, _) = workspace();
    let given = json!({"program": "blender", "script": "import subprocess"});
    let r = run(tool("run_in").unwrap(), &mut w, &given);
    assert!(r.error && r.text.contains("subprocess"), "{}", r.text);
}

#[test]
fn a_moment_is_told_in_seconds_with_its_box() {
    let m = Mark {
        start_ms: 7350,
        end_ms: 10_067,
        did: "Click \"Start a plan\"".into(),
        at: Some([0.857, 0.017, 0.099, 0.064]),
        click_ms: Some(8417),
    };
    let said = moment(&m);
    assert!(
        said.starts_with("7.35 to 10.07: Click \"Start a plan\", click at 8.42"),
        "{said}"
    );
    assert!(said.ends_with("box [0.86, 0.02, 0.10, 0.06]"), "{said}");
}

#[test]
fn what_only_the_user_can_do_is_handed_to_them() {
    let said = stopped(Stop {
        step: 2,
        why: "This signs in.".into(),
        person: true,
    });
    assert!(said.starts_with("Step 2: This signs in.") && said.contains("Tell the user"));
}

#[test]
fn the_tools_without_a_recording_are_known() {
    assert!(ALONE.iter().all(|n| tool(n).is_some()));
}
