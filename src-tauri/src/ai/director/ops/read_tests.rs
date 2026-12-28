use super::super::near::{near, or_near};
use super::*;
use serde_json::json;

const DUR: u32 = 30_000;

fn refused(v: Value) -> String {
    read(&v, DUR).unwrap_err()
}

#[test]
fn a_good_op_reads_as_it_was_given() {
    let v =
        json!({"do": "zoom", "from": 1.5, "to": 4, "scale": 1.8, "at": [0.5, 0.25], "layer": null});
    let (spec, a) = read(&v, DUR).unwrap();
    assert_eq!(spec.name, "zoom");
    assert_eq!((a.ms("from"), a.ms("to")), (Some(1_500), Some(4_000)));
    assert_eq!(a.get::<[f32; 2]>("at"), Some([0.5, 0.25]));
    assert!(!a.has("layer"), "null is the same as leaving it out");
}

#[test]
fn every_refusal_says_what_would_be_right() {
    let zoom = |more: Value| {
        let mut v = json!({"do": "zoom", "from": 1, "to": 4, "scale": 2, "follow": true});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        refused(v)
    };
    for (given, says) in [
        (refused(json!({"from": 1})), "\"do\""),
        (refused(json!({"do": "wobble"})), "The ops are zoom, cut"),
        (refused(json!({"do": "cut", "from": 1})), "needs \"to\""),
        (zoom(json!({"speed": 2})), "no field \"speed\". It has from"),
        (zoom(json!({"to": 40})), "the recording ends at 30"),
        (zoom(json!({"to": 0.5})), "later than \"from\""),
        (zoom(json!({"from": -1})), "0 or later"),
        (zoom(json!({"from": "1"})), "a time in seconds"),
        (zoom(json!({"scale": 9})), "from 1.1 to 5"),
        (zoom(json!({"at": [2, 0]})), "both from 0 to 1"),
        (zoom(json!({"at": [0.5]})), "[x, y]"),
        (
            refused(json!({"do": "layout", "from": 1, "to": 2, "layout": "big"})),
            "one of screen, camera",
        ),
        (
            refused(json!({"do": "text", "from": 1, "to": 2, "text": "  "})),
            "must be words",
        ),
        (
            refused(
                json!({"do": "mark", "kind": "blur", "from": 1, "to": 2, "box": [0.8, 0, 0.5, 0.1]}),
            ),
            "all inside the screen",
        ),
        (
            refused(json!({"do": "remove", "ids": "z0"})),
            "a list of ids",
        ),
    ] {
        assert!(given.contains(says), "{given} does not say {says}");
    }
}

#[test]
fn a_time_just_past_the_end_is_the_end() {
    let v = json!({"do": "cut", "from": 20, "to": 30.04});
    assert_eq!(read(&v, DUR).unwrap().1.ms("to"), Some(DUR));
}

#[test]
fn a_wrong_key_is_answered_with_the_nearest_ones() {
    let keys = ["soft-focus", "tilt", "wet-floor", "black-hole"];
    assert_eq!(near("focus", keys.into_iter()), ["soft-focus"]);
    assert_eq!(near("Soft Focus", keys.into_iter())[0], "soft-focus");
    assert_eq!(near("tilted", keys.into_iter()), ["tilt"]);
    assert_eq!(or_near("zzz", keys.into_iter()), "");
}

#[test]
fn the_schema_and_the_check_come_from_the_same_table() {
    for op in &OPS {
        let schema = super::super::kinds::object(op.fields);
        let props = schema["properties"].as_object().unwrap();
        assert_eq!(props.len(), op.fields.len(), "{}", op.name);
        for f in op.fields {
            let must = schema["required"].as_array().unwrap();
            assert_eq!(
                must.contains(&f.key.into()),
                f.must,
                "{}.{}",
                op.name,
                f.key
            );
        }
    }
}
