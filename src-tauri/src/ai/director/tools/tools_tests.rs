use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::frames::extract::jpeg_dims;
use serde_json::json;

fn ask(w: &mut Workspace, name: &str, given: Value) -> Reply {
    run(tool(name).unwrap(), w, &given)
}

#[test]
fn every_tool_can_be_told_to_an_ai() {
    for t in &TOOLS {
        assert_eq!(t.schema()["type"], "object", "{}", t.name);
        assert!(t.name.chars().all(|c| c.is_ascii_lowercase() || c == '_'));
        assert_eq!(t.say().ends_with(CLOCK), t.timed, "{}", t.name);
        assert!(!format!("{}{}", t.say(), t.schema()).contains('\u{2014}'));
    }
    let ops = &tool("apply").unwrap().schema()["properties"]["ops"]["items"]["anyOf"];
    assert_eq!(
        ops.as_array().unwrap().len(),
        crate::ai::director::ops::table::OPS.len()
    );
}

#[test]
fn the_recording_is_told_in_order_with_places_and_words() {
    let (mut w, _) = workspace();
    let r = ask(&mut w, "look_at_recording", Value::Null);
    let at = |s: &str| {
        r.text
            .find(s)
            .unwrap_or_else(|| panic!("no {s} in {}", r.text))
    };
    assert!(at("Length 30 s. Screen 1920 x 1080, wide. No webcam.") < at("2 clicks"));
    let first = at("5: click at [0.50, 0.50] on nothing clear");
    let said = at("says \"this is the new board\"");
    assert!(first < said && said < at("12: click at [0.80, 0.20] on nothing clear"));
    let part = ask(&mut w, "look_at_recording", json!({"from": 11, "to": 13}));
    assert!(!part.text.contains("says") && part.text.contains("12: click"));
}

#[test]
fn what_is_said_is_never_guessed() {
    let (mut w, _) = workspace();
    w.draft.captions.clear();
    w.take.silence = Some(Vec::new());
    let r = ask(&mut w, "look_at_recording", json!({}));
    assert!(r.text.contains("Do not guess it"), "{}", r.text);
}

#[test]
fn an_edit_becomes_one_step_and_says_what_was_refused() {
    let (mut w, _) = workspace();
    let r = ask(
        &mut w,
        "apply",
        json!({"why": "Closer to the first click", "ops": [
            {"do": "zoom", "from": 4, "to": 8, "scale": 2, "follow": true},
            {"do": "look", "look": "tilted", "from": 1, "to": 3},
            {"do": "cut", "from": 20, "to": 25},
        ]}),
    );
    assert!(!r.error);
    assert!(r
        .text
        .starts_with("2 applied, 1 refused. The finished video is 25 s long"));
    assert!(
        r.text
            .contains("1 zoom: zoom z0 2x: 4 to 8, follows the pointer"),
        "{}",
        r.text
    );
    assert!(r.text.contains("2 look: REFUSED."), "{}", r.text);
    let plan = w.plan();
    assert_eq!(plan.steps.len(), 1);
    assert_eq!(plan.steps[0].why, "Closer to the first click");
    assert_eq!(plan.steps[0].what, "1 zoom, 1 cut");
}

#[test]
fn an_edit_that_would_leave_nothing_is_taken_back() {
    let (mut w, _) = workspace();
    let all = json!({"why": "Shorter", "ops": [{"do": "cut", "from": 0, "to": 30}]});
    let r = ask(&mut w, "apply", all);
    assert!(r.error && r.text.contains("nothing of the video"));
    assert!(w.draft.cuts.is_empty() && w.steps.is_empty());
    let same = json!({"why": "Shape", "ops": [{"do": "aspect", "shape": "source"}]});
    assert!(ask(&mut w, "apply", same).text.contains("nothing changed"));
}

#[test]
fn it_sees_the_draft_on_the_finished_clock_and_the_recording_on_its_own() {
    let (mut w, seen) = workspace();
    let cut = json!({"why": "Shorter", "ops": [{"do": "cut", "from": 2, "to": 6}]});
    ask(&mut w, "apply", cut);
    let r = ask(&mut w, "see", json!({"moments": [1, 4, 10]}));
    assert_eq!(*seen.lock().unwrap(), [(true, 1_000), (true, 6_000)]);
    assert!(r.text.contains("1: 1 s, 2: 10 s"), "{}", r.text);
    assert!(r.text.contains("not shown: 4 s"), "{}", r.text);
    assert!(jpeg_dims(&r.pictures[0]).is_some());
    seen.lock().unwrap().clear();
    ask(&mut w, "see", json!({"moments": [4], "of": "recording"}));
    assert_eq!(*seen.lock().unwrap(), [(false, 4_000)]);
    let none = ask(&mut w, "see", json!({"moments": [4]}));
    assert!(none.error && none.pictures.is_empty());
}

#[test]
fn a_stretch_is_seen_at_even_steps_of_the_finished_video() {
    let (mut w, seen) = workspace();
    let cut = json!({"why": "Shorter", "ops": [{"do": "cut", "from": 2, "to": 6}]});
    ask(&mut w, "apply", cut);
    let r = ask(
        &mut w,
        "see_motion",
        json!({"from": 1, "to": 7, "frames": 3}),
    );
    let out: Vec<u32> = seen.lock().unwrap().iter().map(|s| s.1).collect();
    assert_eq!(out, [1_000, 2_000, 3_000]);
    assert!(r.text.contains("1: 1 s, 2: 6 s, 3: 7 s"), "{}", r.text);
    let long = ask(&mut w, "see_motion", json!({"from": 7, "to": 20}));
    assert!(long.error && long.text.contains("8 s at most"));
}

#[test]
fn pictures_run_out_with_a_word_instead_of_running_on() {
    let (mut w, _) = workspace();
    w.pictures = crate::ai::director::draft::workspace::MOST_PICTURES;
    let r = ask(&mut w, "see", json!({"moments": [1]}));
    assert!(r.error && r.text.contains("Go on with what you know"));
}

#[test]
fn the_effects_are_told_by_group_with_every_setting() {
    let (mut w, _) = workspace();
    let all = ask(&mut w, "list_looks", json!({})).text;
    assert!(all.contains("depth: tilt, close-up") && all.contains("golden: "));
    let depth = ask(&mut w, "list_looks", json!({"group": "depth"})).text;
    assert!(depth.contains("lift: ") && depth.contains("needs box"));
    assert!(depth.contains("  shine: a number from 0 to 1"));
    assert!(!depth.contains("confetti"));
    assert!(all.contains("interface: messages, prompt"));
    assert!(all.contains("material: as made thermal"));
    let screen = ask(&mut w, "list_looks", json!({"group": "screen"})).text;
    assert!(screen.contains("\"words\": {\"like\": key}") && screen.contains("dragged: "));
    assert!(screen.contains("\"made\": {\"like\": key}") && screen.contains("scanned: "));
    let [one, all] =
        ["graphic", "graphics"].map(|g| ask(&mut w, "list_looks", json!({"group": g})).text);
    assert_eq!(one, all);
    let wrong = ask(&mut w, "list_looks", json!({"group": "point"}));
    assert!(wrong.text.contains("The groups: ") && wrong.text.contains("graphics"));
    assert!(wrong.error && wrong.text.contains("point-out"));
}

#[test]
fn the_draft_reads_back_with_ids_and_leaves_captions_out_unless_asked() {
    let (mut w, _) = workspace();
    let zoom = json!({"why": "Closer", "ops": [{"do": "zoom", "from": 4, "to": 8, "scale": 2, "follow": true}]});
    ask(&mut w, "apply", zoom);
    let r = ask(&mut w, "read_edit", json!({})).text;
    assert!(r.contains("zoom z0") && r.contains("1 captions") && !r.contains("cap0"));
    let r = ask(&mut w, "read_edit", json!({"captions": true})).text;
    assert!(
        r.contains("caption cap0 \"this is the new board\": 8 to 10"),
        "{r}"
    );
}

#[test]
fn finishing_leaves_the_summary_and_wrong_input_never_reaches_a_tool() {
    let (mut w, _) = workspace();
    assert!(ask(&mut w, "finish", json!({})).error);
    assert_eq!(w.done, None);
    ask(&mut w, "finish", json!({"summary": "A short video."}));
    assert_eq!(w.plan().note, "A short video.");
    assert!(ask(&mut w, "see", json!({"moment": 1}))
        .text
        .contains("It has moments, of, box"));
    assert!(ask(&mut w, "see", json!([1])).error);
}

#[test]
fn the_user_reads_the_reason_of_an_edit_while_it_runs() {
    let given = json!({"why": "Adding a title at the start"});
    assert_eq!(
        tool("apply").unwrap().doing(&given),
        "Adding a title at the start"
    );
    assert_eq!(
        tool("see").unwrap().doing(&json!({})),
        "Watching the recording"
    );
}

#[test]
fn a_clip_that_is_removed_is_told_with_the_video_it_took() {
    let (mut w, _) = workspace();
    let mut apply = |ops: Value| {
        let given = json!({"why": "a", "ops": ops});
        run(tool("apply").unwrap(), &mut w, &given).text
    };
    apply(json!([{"do": "split", "at": 12}]));
    let said = apply(json!([{"do": "remove", "ids": ["cl0"]}]));
    assert!(
        said.contains("and 12 s of the video went with it"),
        "{said}"
    );
}

#[test]
fn a_scene_gets_a_time_of_its_own_that_can_be_used_at_once() {
    let (mut w, _) = workspace();
    let r = ask(
        &mut w,
        "apply",
        json!({"why": "Opening", "ops": [
            {"do": "scene", "secs": 4, "at": 0},
            {"do": "graphic", "from": 30, "to": 34, "like": "big-number"},
            {"do": "zoom", "from": 30, "to": 33, "scale": 2, "follow": true},
            {"do": "scene", "secs": 2},
        ]}),
    );
    assert!(r.text.contains("3 applied, 1 refused"), "{}", r.text);
    assert!(r
        .text
        .contains("36 s long (the recording 30 s, the last scene ends at 36)"));
    assert!(r.text.contains(": 30 to 34"), "{}", r.text);
    assert!(
        r.text.contains("shows nothing of the recording"),
        "{}",
        r.text
    );
    assert!(w.plan().steps[0].what.starts_with("2 scenes"));
    let all = ask(&mut w, "read_edit", Value::Null).text;
    assert!(
        all.contains("it plays: 30 to 34 (scene), 0 to 30, 34 to 36 (scene)."),
        "{all}"
    );
}

#[test]
fn a_longer_scene_says_where_the_next_one_is_now() {
    let (mut w, _) = workspace();
    let two = json!([{"do": "scene", "secs": 4, "at": 0}, {"do": "scene", "secs": 2}]);
    ask(&mut w, "apply", json!({"why": "Two", "ops": two}));
    let ids: Vec<String> = scene_ids(&w);
    let longer = json!([{"do": "change", "id": ids[0], "secs": 6}]);
    let r = ask(&mut w, "apply", json!({"why": "Longer", "ops": longer}));
    let says = format!("scene {} is at 36 to 38 now", ids[1]);
    assert!(r.text.contains(&says), "{}", r.text);
    let to = json!([{"do": "change", "id": ids[0], "at": 3}]);
    assert!(ask(&mut w, "apply", json!({"why": "Move", "ops": to})).error);
}

#[test]
fn a_fault_in_a_tool_is_an_answer_and_the_draft_lives_on() {
    let broken = Tool {
        name: "see",
        title: "",
        say: "",
        timed: false,
        fields: &[],
        run: |_, _| panic!("min > max"),
    };
    let (mut w, _) = workspace();
    let r = run(&broken, &mut w, &json!({}));
    assert!(r.error && r.text.contains("min > max") && r.text.contains("still there"));
    assert!(!ask(&mut w, "read_edit", json!({})).error);
}

fn scene_ids(w: &Workspace) -> Vec<String> {
    let scenes = w.draft.clips.iter().filter(|c| w.draft.is_scene(c));
    let mut all: Vec<_> = scenes.map(|c| (c.src_in_ms, c.id.clone())).collect();
    all.sort();
    all.into_iter().map(|c| c.1).collect()
}

#[test]
fn a_scene_is_seen_only_as_the_finished_picture() {
    let (mut w, seen) = workspace();
    let scene = json!([{"do": "scene", "secs": 4, "at": 0}]);
    ask(&mut w, "apply", json!({"why": "Opening", "ops": scene}));
    ask(&mut w, "see", json!({"moments": [31, 5]}));
    assert_eq!(*seen.lock().unwrap(), [(true, 1_000), (true, 9_000)]);
    let bare = ask(&mut w, "see", json!({"moments": [31], "of": "recording"}));
    assert!(
        bare.error && bare.text.contains("no recording"),
        "{}",
        bare.text
    );
    let past = ask(&mut w, "see", json!({"moments": [36]}));
    assert!(past.error);
}
