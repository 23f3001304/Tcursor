use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::director::ops::build::tests::put;
use crate::ai::director::tools::{run, tool};
use serde_json::Value;

fn ask(given: Value) -> Reply {
    run(tool("find_design").unwrap(), &mut workspace().0, &given)
}

// The lines of an answer that are ops.
fn ops(said: &str) -> Vec<Value> {
    said.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

#[test]
fn a_question_gets_six_short_answers_of_the_kind_that_was_asked_for() {
    let r = ask(json!({"words": "where do users drop off"}));
    assert!(!r.error);
    assert_eq!(r.text.lines().count(), MOST);
    assert!(
        r.text.contains("where-they-drop-out (form, flows)"),
        "{}",
        r.text
    );
    assert!(r.text.len() < 2400, "{}", r.text.len());
    let r = ask(json!({"words": "old film with dust", "kind": "treatment"}));
    assert!(
        r.text.lines().all(|l| l.contains("(treatment, ")),
        "{}",
        r.text
    );
}

#[test]
fn a_kind_alone_names_all_of_it() {
    let r = ask(json!({"kind": "layout"}));
    let all = library().iter().filter(|e| e.kind == Sort::Layout).count();
    assert_eq!(r.text.lines().count(), all);
}

#[test]
fn what_a_key_gives_back_goes_straight_into_the_film() {
    for keys in [
        "towers",
        "half-and-half",
        "towers, two-thirds, two-inks-on-cream, dealt-out",
        "falls-and-piles-up",
    ] {
        let r = ask(json!({"key": keys}));
        assert!(!r.error, "{keys}: {}", r.text);
        let op = ops(&r.text).remove(0);
        assert_eq!(op["do"], "graphic", "{keys}");
        put(&mut workspace().0, op).unwrap_or_else(|m| panic!("{keys}: {m}"));
    }
}

#[test]
fn a_layout_names_its_places_and_a_form_the_part_to_carry() {
    let r = ask(json!({"key": "towers, one-large-two-small"}));
    assert!(
        r.text.contains("Places of one-large-two-small: main:"),
        "{}",
        r.text
    );
    assert!(
        r.text.contains("To carry into the next picture"),
        "{}",
        r.text
    );
}

#[test]
fn a_treatment_alone_says_what_it_changes() {
    let r = ask(json!({"key": "an-old-reel"}));
    for part in [
        "`art` of a graphic",
        "each of its pictures",
        "Above all its parts",
    ] {
        assert!(r.text.contains(part), "{part}: {}", r.text);
    }
}

#[test]
fn what_is_not_there_is_said_with_what_is_near() {
    let r = ask(json!({"key": "towerz"}));
    assert!(r.error && r.text.contains("towers"), "{}", r.text);
    assert!(ask(json!({"words": "zzzz"})).error);
    assert!(ask(json!({})).error);
    assert!(ask(json!({"key": "towers, needles"})).error);
}
