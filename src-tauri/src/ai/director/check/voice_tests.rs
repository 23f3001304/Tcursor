use crate::ai::director::check::check;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::fixture::workspace;
use crate::ai::director::ops::build::tests::put;
use crate::ai::director::tools;
use crate::edit::ops::api::EditOp;
use crate::edit::ops::sounds::SoundChange;
use crate::edit::speech::{fake::said, SPEECH};
use serde_json::json;

fn say_at(w: &mut Workspace, start_ms: u32, text: &str) {
    let with = SoundChange {
        speech: Some(Box::new(said(text))),
        ..SoundChange::default()
    };
    let op = EditOp::AddSound {
        kind: SPEECH.into(),
        start_ms,
        end_ms: start_ms,
        with,
    };
    w.edit(vec![op]).unwrap();
}

fn apply(w: &mut Workspace, op: serde_json::Value) {
    let given = json!({"why": "a", "ops": [op]});
    let r = tools::run(tools::tool("apply").unwrap(), w, &given);
    assert!(!r.error, "{}", r.text);
}

fn found(w: &mut Workspace, what: &str) -> usize {
    check(w).iter().filter(|l| l.contains(what)).count()
}

#[test]
fn speech_that_goes_past_the_end_is_noticed() {
    let (mut w, _) = workspace();
    say_at(&mut w, 27_000, "one two three four");
    assert_eq!(found(&mut w, "still speaks"), 0);
    say_at(&mut w, 29_200, "five six seven");
    let lines = check(&mut w);
    let line = lines.iter().find(|l| l.contains("still speaks")).unwrap();
    assert!(
        line.contains("snd1") && line.contains("\"seven\""),
        "{line}"
    );
}

#[test]
fn two_voices_at_once_are_noticed() {
    let (mut w, _) = workspace();
    say_at(&mut w, 1_000, "one two three four");
    say_at(&mut w, 3_000, "five six");
    assert_eq!(found(&mut w, "at once"), 0);
    say_at(&mut w, 3_500, "seven");
    assert_eq!(found(&mut w, "at once"), 1);
}

#[test]
fn words_about_which_nothing_is_seen_are_noticed() {
    let (mut w, _) = workspace();
    put(&mut w, json!({"do": "scene", "secs": 10})).unwrap();
    say_at(&mut w, 30_500, "a b c d e f g h i j k l m n o p");
    let part = |at: serde_json::Value| {
        json!({"id": "p", "kind": "box", "x": 100, "y": 100, "w": 900, "h": 500, "fill": "accent",
            "come": {"how": "fade", "at": at}})
    };
    let art = json!({"say": "A box", "parts": [part(json!(0))]});
    apply(
        &mut w,
        json!({"do": "graphic", "from": 30, "to": 40, "art": art}),
    );
    assert_eq!(found(&mut w, "Nothing new comes"), 1);
    let id = w.draft.looks[0].id.clone();
    let on_word = json!({"parts": {"p": {"come": {"at": "h"}}}});
    apply(&mut w, json!({"do": "change", "id": id, "art": on_word}));
    assert_eq!(found(&mut w, "Nothing new comes"), 0);
}

#[test]
fn a_moment_that_waits_for_nothing_is_noticed() {
    let (mut w, _) = workspace();
    say_at(&mut w, 2_000, "one two");
    let art = json!({"say": "A box", "parts": [{"kind": "box", "x": 0, "y": 0, "w": 90, "h": 90,
        "come": {"at": "two"}}]});
    put(
        &mut w,
        json!({"do": "graphic", "from": 1, "to": 6, "art": art}),
    )
    .unwrap();
    assert_eq!(found(&mut w, "waits for"), 0);
    put(&mut w, json!({"do": "remove", "ids": ["snd0"]})).unwrap();
    assert_eq!(found(&mut w, "waits for \"two\""), 1);
}
