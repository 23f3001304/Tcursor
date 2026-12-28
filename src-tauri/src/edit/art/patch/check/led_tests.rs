use crate::edit::art::{patched, Art};
use serde_json::{json, Value};

fn made(v: Value) -> Result<Art, String> {
    patched(&Art::default(), &v)
}

#[test]
fn a_beat_is_known_to_every_formula_and_its_name_is_checked() {
    let with = |beats: Value| {
        made(json!({"beats": beats, "parts": [
            {"id": "a", "kind": "box", "x": "mix(0, 90, sort)", "w": 9, "h": 9},
            {"id": "b", "kind": "line", "curve": ["u * 90", "sort * 9"]},
            {"id": "c", "kind": "words", "text": "{sort * 100:0}"}
        ]}))
    };
    assert!(with(json!({"sort": [[1, 0], [2, 1, "even"]]})).is_ok());
    let why = with(json!({})).unwrap_err();
    assert!(why.contains("\"sort\" is not known"), "{why}");
    for name in ["t", "u", "2nd", "to sort"] {
        let why = with(json!({"sort": 1, name: 1})).unwrap_err();
        assert!(why.contains(&format!("\"beats.{name}\"")), "{why}");
    }
    let why = with(json!({"sort": [[1, 0, "slowly"]]})).unwrap_err();
    assert!(
        why.contains("\"beats.sort\"") && why.contains("smooth"),
        "{why}"
    );
}

#[test]
fn a_beat_can_build_on_others_but_not_on_itself() {
    let with =
        |beats: Value| made(json!({"beats": beats, "parts": [{"kind": "box", "x": "a", "w": 9}]}));
    assert!(with(json!({"a": "z * 2", "z": "high > wide"})).is_ok());
    for circle in [json!({"a": "a + 1"}), json!({"a": "b", "b": "a"})] {
        let why = with(circle).unwrap_err();
        assert!(why.contains("circle"), "{why}");
    }
}

#[test]
fn too_many_units_are_refused_with_a_way_out() {
    let dots = |much: f32, units: f32| {
        made(
            json!({"data": {"all": [["People", much], ["Dogs", 4]]}, "parts": [
            {"id": "dots", "kind": "oval", "w": 9, "h": 9, "many": {"data": "all", "units": units}}]}),
        )
    };
    assert!(dots(900.0, 1.0).is_ok());
    let why = dots(8e9, 1.0).unwrap_err();
    assert!(
        why.contains("\"dots.many\"") && why.contains("\"units\": "),
        "{why}"
    );
    let units = why.rsplit(' ').next().unwrap().parse().unwrap();
    assert!(dots(8e9, units).is_ok(), "{why}");
}

#[test]
fn a_band_takes_one_or_two_formulas_more() {
    let line = |curve: Value| made(json!({"parts": [{"id": "a", "kind": "line", "curve": curve}]}));
    for curve in [
        json!(["u", "0"]),
        json!(["u", "0", "9"]),
        json!(["u", "0", "u", "9"]),
    ] {
        assert!(line(curve).is_ok());
    }
    for curve in [json!(["u"]), json!(["u", "0", "9", "9", "9"])] {
        let why = line(curve).unwrap_err();
        assert!(why.contains("\"a.curve\""), "{why}");
    }
}
