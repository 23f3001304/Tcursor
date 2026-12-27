use super::*;
use crate::edit::ops::api::{apply, EditOp};

fn doc(more: Value) -> EditDoc {
    let mut t = json!({"id": "t0", "start_ms": 1000, "end_ms": 4000, "text": "The *new* board"});
    for (k, v) in more.as_object().unwrap() {
        t[k] = v.clone();
    }
    let mut doc = EditDoc {
        texts: vec![serde_json::from_value(t).unwrap()],
        ..EditDoc::default()
    };
    doc.trim.out_ms = 9000;
    doc
}

fn freed_of(more: Value) -> Look {
    let mut d = doc(more);
    apply(
        &mut d,
        EditOp::TextToFree {
            id: "t0".into(),
            tone: Some("#e8432e".into()),
        },
    );
    assert!(d.texts.is_empty() && d.looks.len() == 1);
    d.looks.remove(0)
}

#[test]
fn it_keeps_its_words_its_time_and_its_place() {
    let k = freed_of(json!({"sub": "for teams", "pos": "bottom_left", "size": "m"}));
    let w = k.words.unwrap();
    assert_eq!(
        (k.start_ms, k.end_ms, k.look.as_str()),
        (1000, 4000, FREE_TEXT)
    );
    assert_eq!(w.text, "The new board\n*for teams*");
    assert!((w.accent.size - SUB_RATIO).abs() < 1e-5 && (w.face.size - 0.058).abs() < 1e-5);
    let [l, _, _, b] = area(
        &w,
        &Ground::flat(&w, [1920.0, 1080.0], [1920.0, 1080.0]),
        3.0,
    );
    assert!((l - MARGIN * 9.0 / 16.0).abs() < 1e-3, "{l}");
    assert!((b - (1.0 - MARGIN)).abs() < 1e-3, "{b}");
}

#[test]
fn it_comes_and_goes_as_before() {
    let w =
        freed_of(json!({"anim_in": "typewriter", "in_ms": 900, "anim_out": "pop", "out_ms": 300}));
    let w = w.words.unwrap();
    assert_eq!((w.from.alpha, w.steps[0].spread), (0.0, 0.9));
    assert!(w.steps[1].end && w.steps[1].to.size == 0.86 && w.steps[1].secs == 0.3);
}

#[test]
fn an_unknown_text_changes_nothing() {
    let mut d = doc(json!({}));
    let was = d.clone();
    apply(
        &mut d,
        EditOp::TextToFree {
            id: "t9".into(),
            tone: None,
        },
    );
    assert_eq!(d, was);
}

#[test]
fn its_style_looks_as_before() {
    let of = |style: &str| {
        *freed_of(json!({"style": style, "pos": "bottom_left"}))
            .words
            .unwrap()
    };
    let (accent, bar, plate, clean) = (of("accent"), of("bar"), of("plate"), of("clean"));
    assert_eq!(
        (accent.ink.tones[0].as_str(), accent.back.kind),
        ("#e8432e", Plate::None)
    );
    assert_eq!(
        (bar.back.kind, bar.back.tone.as_str()),
        (Plate::Side, "#e8432e")
    );
    assert!(
        bar.spot.at[0] > clean.spot.at[0],
        "the line has room at the edge"
    );
    assert_eq!((plate.back.kind, plate.back.alpha), (Plate::All, 0.62));
    assert_eq!(
        [&clean, &plate, &bar].map(|w| w.ink.tones[0].as_str()),
        [WHITE; 3]
    );
    assert_eq!(
        [&clean, &plate, &bar].map(|w| w.ink.shadow > 0.0),
        [true, false, false]
    );
}
