use super::parts::{Beyond, Of, Pixels, Sheets, Under};
use super::*;
use serde_json::{json, Value};

fn full() -> Value {
    serde_json::from_str(include_str!("full.json")).unwrap()
}

fn keys(v: &Value) -> Vec<String> {
    let mut all: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    all.sort();
    all
}

fn made(v: Value) -> Result<Made, String> {
    patched(&Made::default(), &v)
}

fn pixels(with: Value) -> Result<Made, String> {
    made(json!({ "parts": [{ "pixels": with }] }))
}

#[test]
fn the_list_of_keys_has_every_key_and_no_other() {
    let all = full();
    let px = &all["parts"][0]["pixels"];
    let sh = &all["parts"][0]["sheets"];
    let p: Pixels = serde_json::from_value(px.clone()).unwrap();
    let s: Sheets = serde_json::from_value(sh.clone()).unwrap();
    assert_eq!(p.beyond, Beyond::Mirror);
    assert_eq!((s.of, s.under), (Of::Picture, Under::Next));
    assert_eq!(keys(&serde_json::to_value(&p).unwrap()), keys(px));
    assert_eq!(keys(&serde_json::to_value(&s).unwrap()), keys(sh));
    let mut own = all.clone();
    own["parts"] = json!([{ "pixels": px }, { "sheets": sh }]);
    let m: Made = serde_json::from_value(own.clone()).unwrap();
    assert_eq!(keys(&serde_json::to_value(&m).unwrap()), keys(&own));
    // Every formula of a part is handed to the shader.
    assert_eq!(p.formulas().len() + 3, keys(px).len());
    let known = s.places().len() + s.colours().len() + s.frame().len();
    assert_eq!(known + 8, keys(sh).len());
}

#[test]
fn a_change_says_what_is_wrong_with_it() {
    let why = |v: Value| made(v).unwrap_err();
    assert!(why(json!({ "part": [] })).contains("\"part\" is not known"));
    assert!(why(json!({ "name": "x" })).contains("at least one part"));
    let w = pixels(json!({ "gain": "1 +" })).unwrap_err();
    assert!(w.contains("\"gain\" of part 1"), "{w}");
    // A place cannot depend on the colour that is found there.
    let w = pixels(json!({ "x": "red" })).unwrap_err();
    assert!(w.contains("\"x\"") && w.contains("red"), "{w}");
    assert!(pixels(json!({ "red": "green * 0.5" })).is_ok());
    let w = pixels(json!({ "with": "sin = 2", "x": "x" })).unwrap_err();
    assert!(w.contains("already means"), "{w}");
    let twice = json!({
        "knobs": [{ "key": "size" }, { "key": "size" }],
        "parts": [{ "pixels": { "gain": "size" } }]
    });
    assert!(why(twice).contains("already means"));
}

#[test]
fn own_steps_know_the_ones_before_them() {
    let m = json!({ "with": "a1 = x * 2; b1 = a1 + bright; c1 = b1", "x": "a1", "gain": "c1" });
    assert!(pixels(m).is_ok());
    // `b1` needs the colour, so no place can use it.
    let m = json!({ "with": "b1 = bright", "x": "b1" });
    assert!(pixels(m).is_err());
    assert!(pixels(json!({ "with": "b1 = a1; a1 = 2", "gain": "b1" })).is_err());
}

#[test]
fn a_word_of_its_own_brings_names_with_it() {
    let with = |word: Value, on: &str| {
        made(json!({ "word": word, "parts": [{ "pixels": { "gain": on } }] }))
    };
    let go = with(
        json!({ "text": " Go \n now " }),
        "word(x, y) + letter_at(word_n - 1, u, v)",
    )
    .unwrap();
    let word = go.word.clone().unwrap();
    assert_eq!((word.text.as_str(), word.weight), ("Go now", 800));
    let bold = patched(&go, &json!({ "word": { "weight": 5000 } })).unwrap();
    assert_eq!(
        bold.word.clone().unwrap(),
        Word {
            weight: 1000,
            ..word
        }
    );
    assert!(
        patched(&bold, &json!({ "word": null })).is_err(),
        "it still asks for a letter"
    );
    let why = |word: Value, on: &str| with(word, on).unwrap_err();
    assert!(why(Value::Null, "letter_at(0, u, v)").contains("need a word"));
    assert!(why(json!({ "text": " " }), "1").contains("\"text\""));
    // Without a word these names are free, as in effects from before there were any.
    let own =
        |f: &str| made(json!({ "parts": [{ "pixels": { "with": "hole_x = 1", "gain": f } }] }));
    assert!(own("hole_x").is_ok() && with(Value::Null, "word_n").is_err());
    let sheet = json!({ "word": { "text": "Go" }, "parts": [{ "sheets": { "x": "word(0, 0)" } }] });
    assert!(made(sheet).unwrap_err().contains("\"pixels\""));
    let on_words = json!({ "word": { "text": "Go" }, "parts": [{ "pixels": { "words": true } }] });
    assert!(made(on_words).unwrap_err().contains("of its own"));
}

#[test]
fn sheets_and_the_camera_know_different_names() {
    let sheets = |v: Value| made(json!({ "on": "space", "parts": [{ "sheets": v }] }));
    assert!(sheets(json!({ "z": "u * i + r", "turn_y": "p * 20 + px" })).is_ok());
    let w = sheets(json!({ "turn_y": "u" })).unwrap_err();
    assert!(w.contains("turn_y"), "{w}");
    assert!(sheets(json!({ "z": "face" })).is_err());
    assert!(sheets(json!({ "gain": "if(face > 0, 1, 0.2)" })).is_ok());
}

#[test]
fn everything_stays_in_its_bounds() {
    let m = made(json!({
        "name": "n".repeat(90), "come": -3, "go": 900, "fps": 500,
        "tones": ["#ff0000", "red", "#00ff00"],
        "knobs": [{ "key": "a1", "from": 5, "to": 2, "at": 99 }],
        "parts": [{ "sheets": { "many": 9000, "cells": [900, 900], "eye": 400 } }]
    }))
    .unwrap();
    assert_eq!((m.name.len(), m.come, m.go, m.fps), (40, 0.0, 20.0, 60.0));
    assert_eq!(m.tones.len(), 2);
    let k = &m.knobs[0];
    assert_eq!((k.from, k.to, k.at, k.name.as_str()), (5.0, 6.0, 6.0, "a1"));
    let Part::Sheets(s) = &m.parts[0] else {
        panic!("sheets")
    };
    assert_eq!((s.many, s.eye), (parts::MOST_SHEETS, 110.0));
    assert!(s.many * s.cells[0] * s.cells[1] <= parts::MOST_CELLS);
}

#[test]
fn a_knob_is_where_the_user_set_it_or_where_it_begins() {
    let k = Knob {
        key: "size".into(),
        from: 1.0,
        to: 3.0,
        at: 2.0,
        ..Knob::default()
    };
    let set = |v: f32| BTreeMap::from([("size".to_string(), LookValue::Amount(v))]);
    assert_eq!(k.value(&BTreeMap::new()), 2.0);
    assert_eq!(k.value(&set(1.5)), 1.5);
    assert_eq!(k.value(&set(90.0)), 3.0);
}

#[test]
fn a_new_effect_makes_sense_for_everything_it_can_lie_on() {
    for on in On::ALL {
        let m = Made::simple(on.look());
        assert_eq!(m.on, on);
        assert_eq!(check::check(&m), Ok(()));
        assert!(is_made(on.look()));
    }
}
