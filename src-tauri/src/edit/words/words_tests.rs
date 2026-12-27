use super::motion::{Ease, Part, Who};
use super::*;
use serde_json::{json, Value};

fn full() -> Value {
    serde_json::from_str(include_str!("full.json")).unwrap()
}

#[test]
fn the_example_sets_every_key_and_nothing_of_it_is_lost() {
    let w: Words = serde_json::from_value(full()).unwrap();
    let back = serde_json::to_value(&w).unwrap();
    assert!(alike(&back, &full()), "{back:#}\n{:#}", full());
}

// Numbers go through f32 on their way.
fn alike(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-4
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| alike(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|b| alike(v, b)))
        }
        _ => a == b,
    }
}

#[test]
fn a_plain_text_is_saved_as_its_words_only() {
    let w = patched(&Words::default(), &json!({"text": "Hi"})).unwrap();
    assert_eq!(serde_json::to_value(&w).unwrap(), json!({"text": "Hi"}));
}

#[test]
fn a_change_leaves_the_rest_as_it_is() {
    let w = patched(&Words::default(), &full()).unwrap();
    let w = patched(
        &w,
        &json!({"ink": {"rim": 0.1}, "spot": {"at": [0.2, 0.8]}}),
    )
    .unwrap();
    assert_eq!((w.ink.rim, w.ink.glow), (0.1, 0.6));
    assert_eq!((w.spot.at, w.spot.turn), ([0.2, 0.8], -4.0));
    assert_eq!(w.steps[0].ease, Ease::Spring);
    assert_eq!(w.steps[0].who, Who::Part(Part::Accent));
    assert_eq!(w.waves[0].who, Who::Words(vec![0, 2]));
}

#[test]
fn null_puts_a_part_back_and_a_list_takes_the_place_of_the_old_one() {
    let w = patched(&Words::default(), &full()).unwrap();
    let w = patched(
        &w,
        &json!({"ink": null, "steps": [], "accent": {"font": null}}),
    )
    .unwrap();
    assert_eq!(w.ink, Ink::default());
    assert!(w.steps.is_empty());
    assert_eq!((w.accent.font, w.accent.size), (None, 1.3));
}

#[test]
fn a_new_style_or_motion_takes_only_its_own_kind_along() {
    let on = |w: &Words, v: Value| patched(w, &v).unwrap();
    let red = on(
        &Words::default(),
        json!({"text": "Hi", "style": "poster-red", "motion": "slam"}),
    );
    let flat = red.behind.tone.clone();
    assert!(flat.is_some() && !red.play.is_empty());
    let calm = on(&red, json!({"motion": "fade"}));
    assert_eq!(
        (&calm.behind, &calm.face),
        (&red.behind, &red.face),
        "the look stays"
    );
    assert!(calm.play.is_empty());
    let clean = on(&red, json!({"style": "clean"}));
    assert_eq!((clean.behind, clean.face), Default::default());
    assert_eq!(clean.play, red.play, "the movement stays");
    let own = on(&red, json!({"face": {"size": 0.5}}));
    let own = on(&own, json!({"style": "clean"}));
    assert_eq!(own.face.size, 0.5, "what somebody chose themselves stays");
}

#[test]
fn a_whole_ready_made_text_leaves_nothing_of_the_old_one() {
    let old = patched(
        &Words::default(),
        &json!({"text": "Old", "echo": {"many": 3}, "spot": {"turn": 9}}),
    );
    let new = patched(&old.unwrap(), &json!({"like": "rise", "text": "New"})).unwrap();
    let fresh = patched(&Words::default(), &json!({"like": "rise", "text": "New"})).unwrap();
    assert_eq!(new, fresh);
}

#[test]
fn what_is_wrong_is_said_plainly() {
    let no = |v: Value| patched(&Words::default(), &v).unwrap_err();
    assert!(no(json!({"ink": {"colour": "#fff"}})).contains("\"ink.colour\" is not known"));
    assert!(no(json!({"steps": [{"to": {"rotate": 3}}]})).contains("\"steps.to.rotate\""));
    let ease = no(json!({"steps": [{"ease": "elastic"}]}));
    assert!(
        ease.starts_with("\"steps\"") && ease.contains("spring"),
        "{ease}"
    );
    assert!(no(json!("Hi")).contains("object"));
}

#[test]
fn numbers_out_of_bounds_are_brought_back_and_false_colours_dropped() {
    let w = patched(
        &Words::default(),
        &json!({
            "text": "x".repeat(900),
            "face": {"size": 90, "weight": 0},
            "ink": {"tones": ["red", "#ff0000"], "rim_tone": "blue"},
            "from": {"alpha": 7, "y": -999},
            "waves": [{"what": "alpha", "much": 30, "secs": 0}],
        }),
    )
    .unwrap();
    assert_eq!(w.text.len(), MAX_CHARS);
    assert_eq!((w.face.size, w.face.weight), (1.0, 1));
    assert_eq!(
        (w.ink.tones, w.ink.rim_tone),
        (vec!["#ff0000".into()], None)
    );
    assert_eq!((w.from.alpha, w.from.y), (1.0, -40.0));
    assert_eq!((w.waves[0].much, w.waves[0].secs), (1.0, 0.05));
    let none = patched(&Words::default(), &json!({"ink": {"tones": []}})).unwrap();
    assert_eq!(none.ink.tones, Ink::default().tones);
}
