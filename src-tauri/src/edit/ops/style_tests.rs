use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};
use crate::settings::background::BackgroundKind;
use crate::settings::model::ClickFxStyle;
use serde_json::{json, Value};

fn put(doc: &mut EditDoc, style: Value) {
    apply(doc, EditOp::SetStyle { style });
}

#[test]
fn only_what_is_named_changes() {
    let mut doc = EditDoc::default();
    let was = doc.settings.clone();
    put(
        &mut doc,
        json!({"background": {"kind": "solid", "solid": [242, 211, 164]}, "clickfx": {"style": "none"}}),
    );
    let s = &doc.settings;
    assert_eq!(s.background.kind, BackgroundKind::Solid);
    assert_eq!(s.background.solid, [242, 211, 164]);
    assert_eq!(s.background.gradient_to, was.background.gradient_to);
    assert_eq!(s.clickfx.style, ClickFxStyle::None);
    assert_eq!(s.clickfx.color, was.clickfx.color);
    assert_eq!((&s.cursor, &s.appearance), (&was.cursor, &was.appearance));
}

#[test]
fn a_value_can_be_taken_away_again() {
    let mut doc = EditDoc::default();
    put(
        &mut doc,
        json!({"captions": {"highlight_color": [1, 2, 3]}}),
    );
    assert_eq!(doc.settings.captions.highlight_color, Some([1, 2, 3]));
    put(&mut doc, json!({"captions": {"highlight_color": null}}));
    assert_eq!(doc.settings.captions.highlight_color, None);
}

#[test]
fn keys_and_nonsense_are_out_of_reach() {
    let mut doc = EditDoc::default();
    let was = doc.settings.clone();
    put(
        &mut doc,
        json!({"hotkeys": {"zoom_hold": "A"}, "ai_model": "x"}),
    );
    put(&mut doc, json!({"background": {"kind": "sky"}}));
    put(&mut doc, json!("red"));
    assert_eq!(doc.settings, was);
}
