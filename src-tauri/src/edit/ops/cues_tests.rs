use super::*;
use crate::edit::art::GRAPHIC;
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::ops::looks::LookChange;
use crate::edit::ops::sounds::SoundChange;
use crate::edit::speech::{fake::said, SPEECH};
use serde_json::{json, Value};

fn with(text: &str) -> SoundChange {
    SoundChange {
        speech: Some(Box::new(said(text))),
        ..SoundChange::default()
    }
}

// A scene of 6 s after a recording of 10 s, with something said from its first second on and a drawing over it.
fn film(text: &str, parts: Value) -> EditDoc {
    let mut doc = EditDoc {
        clip_ms: 10_000,
        ..EditDoc::default()
    };
    apply(
        &mut doc,
        EditOp::AddScene {
            at_ms: None,
            ms: 6_000,
        },
    );
    let speech = EditOp::AddSound {
        kind: SPEECH.into(),
        start_ms: 11_000,
        end_ms: 0,
        with: with(text),
    };
    apply(&mut doc, speech);
    let art = LookChange {
        art: Some(json!({"say": "Test", "parts": parts})),
        ..LookChange::default()
    };
    let look = EditOp::AddLook {
        look: GRAPHIC.into(),
        start_ms: 10_000,
        end_ms: 16_000,
        with: art,
    };
    apply(&mut doc, look);
    doc
}

fn art(doc: &EditDoc) -> &Art {
    doc.looks[0].art.as_deref().unwrap()
}

#[test]
fn a_part_comes_on_its_word_and_leaves_on_another() {
    let part = json!([{"id": "a", "kind": "box", "w": 10, "h": 10,
        "come": {"at": "two"}, "go": {"at": "four -0.1", "secs": 0.4},
        "x": [["three", 0], ["three +0.5", 100]]}]);
    let doc = film("one two three four", part);
    let p = &art(&doc).parts[0];
    assert_eq!(p.come.as_ref().unwrap().at.secs, 1.5);
    // It begins to leave at 2.4 s and is gone 0.4 s later, 3.2 s before the end.
    let go = p.go.as_ref().unwrap().at.secs;
    assert!((go - 3.2).abs() < 0.001, "{go}");
    let x = serde_json::to_value(p.x.as_ref().unwrap()).unwrap();
    assert_eq!(x, json!([["three = 2", 0.0], ["three +0.5 = 2.5", 100.0]]));
    assert!(unsaid(&doc).is_empty());
}

#[test]
fn moments_follow_when_it_is_moved_or_said_again() {
    let part = json!([{"kind": "box", "w": 10, "h": 10, "come": {"at": "Two"}}]);
    let mut doc = film("one two three", part);
    let at = |doc: &EditDoc| art(doc).parts[0].come.as_ref().unwrap().at.secs;
    let update = |doc: &mut EditDoc, with| {
        let id = "snd0".into();
        apply(doc, EditOp::UpdateSound { id, with });
    };
    let later = SoundChange {
        start_ms: Some(12_000),
        end_ms: Some(13_500),
        ..SoundChange::default()
    };
    update(&mut doc, later);
    assert_eq!(at(&doc), 2.5);
    update(&mut doc, with("one and only two, three"));
    assert_eq!(at(&doc), 3.5);
    // Nobody says it any more: it stays, and that is told.
    update(&mut doc, with("something else"));
    assert_eq!(at(&doc), 3.5);
    let left = unsaid(&doc);
    assert_eq!(
        (left[0].cue.as_str(), left[0].said.as_str()),
        ("Two", "something else")
    );
}

#[test]
fn several_words_and_the_second_time_are_found() {
    let part = json!([
        {"kind": "box", "w": 10, "h": 10, "come": {"at": "a click"}},
        {"kind": "box", "w": 10, "h": 10, "come": {"at": "click #2"}},
        {"kind": "box", "w": 10, "h": 10, "come": {"at": "never said"}},
    ]);
    let doc = film("click or a click.", part);
    let at = |i: usize| art(&doc).parts[i].come.as_ref().unwrap().at.secs;
    assert_eq!((at(0), at(1)), (2.0, 2.5));
    assert_eq!(unsaid(&doc).len(), 1);
}

#[test]
fn the_camera_keeps_its_order() {
    let mut doc = film("one two three", json!([{"kind": "box", "w": 10, "h": 10}]));
    let view = json!({"view": [{"at": 0}, {"at": "three"}, {"at": "two"}]});
    let with = LookChange {
        art: Some(view),
        ..LookChange::default()
    };
    let id = doc.looks[0].id.clone();
    apply(&mut doc, EditOp::UpdateLook { id, with });
    let at: Vec<f32> = art(&doc).view.iter().map(|s| s.at.secs).collect();
    assert_eq!(at, [0.0, 1.5, 2.0]);
}
