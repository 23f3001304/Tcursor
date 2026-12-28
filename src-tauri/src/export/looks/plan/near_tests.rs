use super::*;
use crate::edit::art::{patched, GRAPHIC};
use serde_json::{json, Value};

fn block(id: &str, (start_ms, end_ms): (u32, u32), art: Value) -> Look {
    let mut k: Look = serde_json::from_value(json!({
        "id": id, "look": GRAPHIC, "start_ms": start_ms, "end_ms": end_ms
    }))
    .unwrap();
    k.art = Some(patched(&Art::default(), &art).unwrap().into());
    k
}

fn sun(more: Value) -> Value {
    json!({"parts": [{"id": "all", "kind": "group", "parts": [{"id": "sun", "kind": "picture", "asset": more}]}]})
}

fn moon(part: &str) -> Value {
    json!({"parts": [{"id": "moon", "kind": "oval", "come": {"how": "carry", "part": part}}]})
}

#[test]
fn a_drawing_goes_on_from_the_one_that_ends_where_it_begins_and_has_the_part() {
    let looks = [
        block("a", (0, 2000), sun(json!("@3.5"))),
        block("b", (2000, 5000), moon("sun")),
        block("c", (5000, 6000), moon("star")),
    ];
    let found = |i: usize| before(&looks, &looks[i]).map(|n| (n.look.id.as_str(), n.len));
    assert_eq!(found(1), Some(("a", 2.0)));
    assert_eq!((found(0), found(2)), (None, None));
    assert!(next(&looks, &looks[0]).is_some() && next(&looks, &looks[1]).is_none());
    let apart = [looks[0].clone(), block("b", (2100, 5000), moon("sun"))];
    assert!(before(&apart, &apart[1]).is_none() && next(&apart, &apart[0]).is_none());
}

#[test]
fn what_the_old_drawing_shows_of_the_recording_is_there_for_the_new_one_too() {
    let looks = [
        block("a", (0, 2000), sun(json!("@3.5"))),
        block("b", (2000, 5000), moon("sun")),
    ];
    let (shows, moments) = films(&looks[1], before(&looks, &looks[1]));
    assert_eq!((shows, moments), (vec![Film::Moment(3500)], vec![3500]));
    assert_eq!(films(&looks[1], None), Default::default());
}

#[test]
fn an_object_that_goes_over_is_cut_out_for_both() {
    let cut = json!({"parts": [{"id": "me", "kind": "picture", "asset": "@cam", "only": "o3"}]});
    let looks = [
        block("a", (0, 2000), cut),
        block("b", (2000, 5000), moon("me")),
    ];
    let me = [(Film::Cam, "o3".to_string())];
    assert_eq!(cuts(&looks[1], before(&looks, &looks[1])), me);
    assert!(cuts(&looks[1], None).is_empty());
}
