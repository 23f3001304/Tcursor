use super::*;
use crate::ai::director::check::check;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use crate::edit::art::ready::graphics::graphics;
use crate::edit::art::{patched, GRAPHIC};
use serde_json::{json, Value};

fn found(ops: Value) -> Vec<String> {
    let (mut w, _) = workspace();
    let r = run(
        tool("apply").unwrap(),
        &mut w,
        &json!({"why": "Test", "ops": ops}),
    );
    assert!(!r.text.contains("REFUSED"), "{}", r.text);
    check(&mut w)
}

#[test]
fn a_graphic_that_is_gone_before_it_is_read_is_named_with_the_time_it_needs() {
    let op = |to: u32| json!([{"do": "graphic", "from": 1, "to": to, "like": "bars"}]);
    let short = found(op(3));
    assert!(short.iter().any(|l| l.contains("is on for 2")), "{short:?}");
    let long = found(op(10));
    assert!(!long.iter().any(|l| l.contains("is on for")), "{long:?}");
}

#[test]
fn letters_nobody_can_read_are_named_by_their_part() {
    let art = json!({"say": "Tiny", "parts": [{"id": "foot", "kind": "words", "text": "Source", "size": 12}]});
    let all = found(json!([{"do": "graphic", "from": 1, "to": 6, "art": art}]));
    assert!(
        all.iter()
            .any(|l| l.contains("foot") && l.contains("too small")),
        "{all:?}"
    );
}

#[test]
fn every_ready_made_graphic_has_the_time_it_says_and_letters_that_can_be_read() {
    let mut found = Vec::new();
    for g in graphics() {
        let art = patched(&Art::default(), &json!({"like": g.key})).unwrap();
        let mut doc = EditDoc::default();
        let mut k =
            crate::export::looks::plan::given::Given::look(GRAPHIC, 0, (g.secs * 1000.0) as u32);
        k.art = Some(Box::new(art));
        doc.looks.push(k);
        let all = [too_short(&doc, &Clock::of(&doc, 600_000)), too_small(&doc)].concat();
        found.extend(
            all.into_iter()
                .map(|l| format!("{} for {} s: {l}", g.key, g.secs)),
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn what_stands_between_braces_is_no_word_to_read() {
    assert_eq!(plain("{0>128} videos {name}, all of them"), 5);
}
