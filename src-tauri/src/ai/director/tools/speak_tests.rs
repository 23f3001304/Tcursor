use super::*;
use crate::ai::director::draft::keep::replay;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use crate::make::fake::Place;
use serde_json::{json, Value};

fn ask(w: &mut Workspace, name: &str, given: Value) -> Reply {
    run(tool(name).unwrap(), w, &given)
}

fn ready(name: &str) -> (Workspace, Place) {
    let (mut w, _) = workspace();
    let place = Place::new(name);
    w.making.bench = Some(place.0.clone());
    (w, place)
}

fn span(w: &Workspace, id: &str) -> (u32, u32) {
    let s = w.draft.sounds.iter().find(|s| s.id == id).unwrap();
    (s.start_ms, s.end_ms)
}

#[test]
fn a_narration_gets_a_scene_and_a_block_for_each_paragraph() {
    let (mut w, _place) = ready("speak-scene");
    let given =
        json!({"why": "Telling it", "say": ["One is here. Two is here.", "Three."], "pause": 1});
    let r = ask(&mut w, "speak", given);
    assert!(!r.error, "{}", r.text);
    let scene = w.draft.clips.last().unwrap().clone();
    assert_eq!(scene.src_in_ms, 30_000);
    let place = format!("the new scene {}, 30 to ", scene.id);
    assert!(r.text.contains(&place), "{}", r.text);
    let (first, last) = (span(&w, "snd0"), span(&w, "snd1"));
    assert_eq!(first.0, 30_000 + BEFORE_MS);
    assert_eq!(last.0, first.1 + 1_000);
    assert!(scene.src_out_ms.abs_diff(last.1 + AFTER_MS) <= 1);
    // A line for each sentence, a time for each word.
    let two = w.draft.sounds[0].speech.as_deref().unwrap().words[3].start_ms;
    let line = format!(
        "\n  {} Two | ",
        crate::ai::director::draft::time::say(first.0 + two)
    );
    assert!(r.text.contains(&line), "{line} {}", r.text);
    assert_eq!((w.steps.len(), w.steps[0].why.as_str()), (1, "Telling it"));
    assert!(
        w.plan().steps[0].what.contains("2 paragraphs spoken"),
        "{}",
        w.plan().steps[0].what
    );
}

#[test]
fn said_again_the_pictures_and_all_behind_go_along() {
    let (mut w, _place) = ready("speak-again");
    let given = json!({"why": "a", "say": ["The mouse clicks here.", "And it ends."]});
    ask(&mut w, "speak", given);
    let (from, to) = (30.0, w.ends_ms() as f64 / 1000.0);
    let art = json!({"say": "A dot", "parts": [{"id": "dot", "kind": "oval", "x": 0, "y": 0, "w": 90, "h": 90,
        "come": {"at": "clicks"}}]});
    let op = json!({"do": "graphic", "from": from, "to": to, "art": art});
    let r = ask(&mut w, "apply", json!({"why": "b", "ops": [op]}));
    assert!(!r.error, "{}", r.text);
    let come = |w: &Workspace| {
        let art = w.draft.looks[0].art.as_deref().unwrap();
        art.parts[0].come.as_ref().unwrap().at.secs
    };
    let (was, second, end) = (come(&w), span(&w, "snd1").0, w.ends_ms());
    let given =
        json!({"why": "c", "id": "snd0", "say": ["The very small grey mouse clicks here."]});
    let r = ask(&mut w, "speak", given);
    assert!(!r.error, "{}", r.text);
    let by = w.ends_ms() - end;
    assert!(by > 500, "{by}");
    assert_eq!(span(&w, "snd1").0, second + by);
    assert!(
        (come(&w) - was - by as f32 / 1000.0).abs() < 0.02,
        "{} {was} {by}",
        come(&w)
    );
    assert_eq!(w.draft.looks[0].end_ms, w.ends_ms());

    // What was decided on the draft is the same on the edit of the user.
    let mut doc = w.take.doc.clone();
    assert!(replay(&mut doc, &w.plan(), &[]).is_empty());
    assert_eq!(doc, w.draft);
}

#[test]
fn a_word_that_nobody_says_is_turned_down_with_those_that_are() {
    let (mut w, _place) = ready("speak-unsaid");
    ask(
        &mut w,
        "speak",
        json!({"why": "a", "say": ["The mouse clicks here."], "at": 2}),
    );
    assert_eq!(span(&w, "snd0").0, 2_000);
    let art = json!({"say": "A dot", "parts": [{"kind": "oval", "w": 90, "h": 90, "come": {"at": "press"}}]});
    let op = json!({"do": "graphic", "from": 1, "to": 9, "art": art});
    let r = ask(&mut w, "apply", json!({"why": "b", "ops": [op]}));
    assert!(
        r.error && r.text.contains("\"press\"") && r.text.contains("The mouse clicks here."),
        "{}",
        r.text
    );
    assert!(w.draft.looks.is_empty());
}

#[test]
fn it_says_what_is_wrong() {
    let (mut w, _place) = ready("speak-wrong");
    let r = ask(
        &mut w,
        "speak",
        json!({"why": "a", "say": ["Hello."], "voice": "Hugh"}),
    );
    assert!(r.error && r.text.contains("Ada, Otto"), "{}", r.text);
    let r = ask(
        &mut w,
        "speak",
        json!({"why": "a", "say": ["Hello there."], "at": 29.9}),
    );
    assert!(r.text.contains("cut off"), "{}", r.text);
    let r = ask(
        &mut w,
        "speak",
        json!({"why": "a", "id": "z0", "say": ["Hello."]}),
    );
    assert!(
        r.error && r.text.contains("nothing that was said"),
        "{}",
        r.text
    );
    let op = json!({"do": "sound", "kind": "speech", "at": 3});
    let r = ask(&mut w, "apply", json!({"why": "a", "ops": [op]}));
    assert!(r.text.contains("The tool speak"), "{}", r.text);
    w.making.bench = None;
    let r = ask(&mut w, "speak", json!({"why": "a", "say": ["Hello."]}));
    assert!(r.error && r.text.contains("on the screen"), "{}", r.text);
}

#[test]
fn captions_come_from_the_words_and_follow_them() {
    let (mut w, _place) = ready("speak-captions");
    ask(
        &mut w,
        "speak",
        json!({"why": "a", "say": ["The mouse clicks here."], "at": 12}),
    );
    let op = json!({"do": "captions"});
    let r = ask(&mut w, "apply", json!({"why": "b", "ops": [op]}));
    assert!(!r.error, "{}", r.text);
    let own = |w: &Workspace| {
        let all = w.draft.captions.iter().filter(|c| c.start_ms >= 12_000);
        all.map(|c| c.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(own(&w), ["The mouse clicks here."]);
    assert_eq!(w.draft.captions.len(), 2, "the others stay");
    ask(
        &mut w,
        "speak",
        json!({"why": "c", "id": "snd0", "say": ["Nothing moves."]}),
    );
    assert_eq!(own(&w), ["Nothing moves."]);
}
