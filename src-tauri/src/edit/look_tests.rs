use super::*;

const OLD: &str = r#"{"id":"look0","look":"tilt","start_ms":1000,"end_ms":5000}"#;

#[test]
fn a_look_with_only_its_name_and_times_gets_the_usual_rest() {
    let k: Look = serde_json::from_str(OLD).unwrap();
    assert_eq!(k.strength, DEFAULT_STRENGTH);
    assert!(!k.whole && k.set.is_empty() && k.rect.is_none());
    assert!(k.parts.is_empty() && k.stills.is_empty());
    assert_eq!(k.layer, 0);
}

#[test]
fn what_was_never_changed_is_not_written_down() {
    let k: Look = serde_json::from_str(OLD).unwrap();
    let json = serde_json::to_value(&k).unwrap();
    for key in ["set", "rect", "parts", "stills", "only"] {
        assert!(json.get(key).is_none(), "{key} was written");
    }
}

#[test]
fn everything_that_was_changed_comes_back() {
    let k = Look {
        id: "look3".into(),
        look: "circle".into(),
        start_ms: 10,
        end_ms: 20,
        whole: true,
        strength: 0.25,
        set: BTreeMap::from([
            ("shape".into(), LookValue::Word("box".into())),
            ("size".into(), LookValue::Amount(0.5)),
        ]),
        rect: Some([0.1, 0.2, 0.3, 0.4]),
        parts: vec![[0.0, 0.0, 0.5, 0.5]],
        stills: vec![1, 2],
        words: None,
        made: None,
        art: None,
        stand: Default::default(),
        only: None,
        layer: 4,
        flush: (false, false),
    };
    let json = serde_json::to_string(&k).unwrap();
    assert_eq!(serde_json::from_str::<Look>(&json).unwrap(), k);
}

#[test]
fn a_whole_number_is_an_amount_and_digits_in_quotes_are_words() {
    let set: Vec<LookValue> = serde_json::from_str(r#"[1, 0.5, "1"]"#).unwrap();
    assert_eq!(
        set,
        [
            LookValue::Amount(1.0),
            LookValue::Amount(0.5),
            LookValue::Word("1".into())
        ]
    );
}
