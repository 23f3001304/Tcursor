use super::super::tests::{after, says};
use serde_json::{json, Value};

fn click(at: f32) -> Value {
    json!({"do": "sound", "kind": "click", "at": at})
}

#[test]
fn a_film_with_fast_moves_and_no_sound_is_named() {
    let quick = |from: u32| json!({"do": "zoom", "from": from, "to": from + 3, "scale": 2, "at": [0.5, 0.5], "feel": "quick"});
    let burn = json!({"do": "look", "look": "burn", "from": 14, "to": 15});
    let mut film = vec![quick(2), quick(8), burn];
    let silent = after(json!(film));
    assert!(
        says(&silent, "There are 3 fast moves and no sound at all"),
        "{silent:?}"
    );
    film.push(click(5.0));
    assert!(!says(&after(json!(film)), "no sound at all"));
    let few = after(json!([quick(2), quick(8)]));
    assert!(!says(&few, "no sound at all"));
    let calm: Vec<Value> = [2, 8, 14]
        .map(|from| json!({"do": "zoom", "from": from, "to": from + 5, "scale": 2, "at": [0.5, 0.5]}))
        .into();
    assert!(!says(&after(json!(calm)), "no sound at all"));
}

#[test]
fn a_sound_every_second_is_too_much() {
    let row = |every: f32| {
        (0..7)
            .map(|i| click(2.0 + i as f32 * every))
            .collect::<Vec<_>>()
    };
    let found = after(json!(row(1.0)));
    assert!(
        says(
            &found,
            "There are 7 sounds from 2 to 8 s, about one every second"
        ),
        "{found:?}"
    );
    assert!(!says(&after(json!(row(3.0))), "about one every second"));
    let mut fast = vec![json!({"do": "speed", "from": 0, "to": 30, "times": 4})];
    fast.extend(row(3.0));
    assert!(
        says(&after(json!(fast)), "about one every second"),
        "closer together when the video plays faster"
    );
}
