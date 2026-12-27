use super::super::tests::{no, put};
use crate::ai::director::draft::blocks::{blocks, line, BlockKind};
use crate::ai::director::fixture::workspace;
use crate::edit::look::LookValue;
use serde_json::json;

#[test]
fn a_text_is_made_with_its_own_letters_and_movement() {
    let (mut w, _) = workspace();
    let v = json!({"do": "text", "from": 1, "to": 4, "text": "Boards"});
    put(&mut w, v).unwrap();
    let k = &w.draft.looks[0];
    let words = k.words.as_deref().unwrap();
    assert_eq!(
        (k.look.as_str(), words.text.as_str()),
        ("free-text", "Boards")
    );
    assert!(!words.steps.is_empty(), "it does not pop up by itself");
    let v = json!({"do": "text", "from": 2, "to": 5, "text": "Two", "words": {"style": "poster-red", "motion": "slam"}});
    put(&mut w, v).unwrap();
    assert_ne!(w.draft.looks[0].layer, w.draft.looks[1].layer, "own rows");
    let v =
        json!({"do": "change", "id": "look1", "text": "Three", "words": {"face": {"size": 0.3}}});
    put(&mut w, v).unwrap();
    let words = w.draft.looks[1].words.as_deref().unwrap();
    assert_eq!((words.text.as_str(), words.face.size), ("Three", 0.3));
    assert_eq!(words.motion, "slam", "untouched");
    let bad = json!({"do": "change", "id": "look1", "words": {"face": {"sise": 0.3}}});
    no(&mut w, bad, "\"face.sise\" is not known");
    let bad = json!({"do": "text", "from": 2, "to": 5, "text": "Two", "words": {"play": [{"y": "sinus(t)"}]}});
    no(&mut w, bad, "sinus");
    let v = json!({"do": "text", "from": 6, "to": 9, "text": "Wet", "made": {"like": "wet-ink"}, "set": {"wet": 0.1}});
    no(
        &mut w,
        json!({"do": "text", "from": 6, "to": 9, "text": "Wet", "made": {"like": "dive"}}),
        "works on its letters",
    );
    no(
        &mut w,
        json!({"do": "text", "from": 6, "to": 9, "text": "Wet", "made": {"like": "wet-ink"}, "set": {"dry": 1}}),
        "There are wet",
    );
    put(&mut w, v).unwrap();
    let k = &w.draft.looks[2];
    assert_eq!(k.words.as_deref().unwrap().text, "Wet");
    assert!(k.made.is_some() && k.set.contains_key("wet"));
    let all = blocks(&w.draft);
    let mut looks = all.iter().filter(|b| b.kind == BlockKind::Look);
    assert!(looks.all(|b| b.op() == "text" && b.many() == "texts"));
    put(&mut w, json!({"do": "clear", "what": "texts"})).unwrap();
    assert!(w.draft.looks.is_empty());
}

#[test]
fn an_effect_can_be_taken_changed_and_written() {
    let (mut w, _) = workspace();
    no(
        &mut w,
        json!({"do": "effect", "from": 1, "to": 2}),
        "it needs \"like\"",
    );
    no(
        &mut w,
        json!({"do": "effect", "from": 1, "to": 2, "like": "diver"}),
        "diver",
    );
    no(
        &mut w,
        json!({"do": "effect", "from": 1, "to": 2, "like": "wet-ink"}),
        "Use the op text",
    );
    no(
        &mut w,
        json!({"do": "effect", "whole": true, "like": "dive"}),
        "needs \"from\" and \"to\"",
    );
    let v = json!({"do": "effect", "from": 1, "to": 1.7, "like": "dive", "set": {"far": 0.8}});
    put(&mut w, v).unwrap();
    assert_eq!(w.draft.looks[0].look, "made-cut");
    assert_eq!(w.draft.looks[0].set["far"], LookValue::Amount(0.8));
    no(
        &mut w,
        json!({"do": "change", "id": "look0", "set": {"far": 90}}),
        "goes from 0.2 to 4",
    );
    put(
        &mut w,
        json!({"do": "change", "id": "look0", "made": {"name": "Deeper"}}),
    )
    .unwrap();
    assert_eq!(blocks(&w.draft)[0].name, "Deeper");
    let own =
        json!({"name": "Softer", "on": "window", "parts": [{"pixels": {"blur": "0.01 * p"}}]});
    put(&mut w, json!({"do": "effect", "whole": true, "made": own})).unwrap();
    assert_eq!(
        (w.draft.looks[1].look.as_str(), w.draft.looks[1].whole),
        ("made-window", true)
    );
    let bad = json!({"name": "Bad", "parts": [{"pixels": {"blur": "0.01 * q9"}}]});
    no(
        &mut w,
        json!({"do": "effect", "from": 1, "to": 2, "made": bad}),
        "q9",
    );
    let all: Vec<String> = blocks(&w.draft).iter().map(line).collect();
    assert!(
        all[0].starts_with("effect look0 Deeper: 1 to 1.7, made {"),
        "{all:?}"
    );
    assert!(
        all[1].starts_with("effect look1 Softer: whole video, made {"),
        "{all:?}"
    );
    no(
        &mut w,
        json!({"do": "look", "look": "made-window", "from": 1, "to": 2}),
        "the op \"effect\"",
    );
}
