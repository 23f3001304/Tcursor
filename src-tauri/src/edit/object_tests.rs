use super::*;

#[test]
fn an_object_with_only_its_name_is_a_box_on_the_screen() {
    let o: Object = serde_json::from_str(r#"{"id":"o1","name":"Card"}"#).unwrap();
    assert_eq!((o.of, o.kind), (Of::Screen, Kind::Box));
    let json = serde_json::to_value(&o).unwrap();
    for key in ["rect", "points", "say", "round"] {
        assert!(json.get(key).is_none(), "{key} was written");
    }
}

#[test]
fn numbers_out_of_bounds_are_brought_back() {
    let o = Object {
        rect: Some([0.9, -1.0, 0.5, 0.5]),
        points: vec![[2.0, f32::NAN, 0.7]],
        round: -4.0,
        at_ms: 90_000,
        start_ms: 8000,
        end_ms: 90_000,
        ..Object::default()
    };
    let o = o.tidy(5000);
    assert_eq!(o.rect, Some([0.5, 0.0, 0.5, 0.5]));
    assert_eq!(o.points, [[1.0, 0.5, 1.0]]);
    assert_eq!(
        (o.round, o.at_ms, o.start_ms, o.end_ms),
        (0.0, 5000, 5000, 5000)
    );
}

#[test]
fn a_thing_needs_a_place_or_words_and_a_person_needs_nothing() {
    let of = |kind| Object {
        kind,
        ..Object::default()
    };
    assert!(!of(Kind::Box).told() && !of(Kind::Thing).told() && of(Kind::Person).told());
    let said = Object {
        say: Some("the logo".into()),
        ..of(Kind::Thing)
    };
    let not_here = Object {
        points: vec![[0.5, 0.5, 0.0]],
        ..of(Kind::Thing)
    };
    assert!(said.told() && !not_here.told());
}

#[test]
fn only_writes_down_what_is_not_usual() {
    let o: Only = serde_json::from_str(r#"{"object":"o1"}"#).unwrap();
    assert_eq!(serde_json::to_string(&o).unwrap(), r#"{"object":"o1"}"#);
    let o = Only {
        soft: f32::NAN,
        grow: -900.0,
        ..o
    };
    let o = o.tidy();
    assert_eq!((o.soft, o.grow), (0.0, -200.0));
}
