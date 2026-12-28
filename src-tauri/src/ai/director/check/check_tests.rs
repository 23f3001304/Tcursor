use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use serde_json::{json, Value};

pub fn after(ops: Value) -> Vec<String> {
    let (mut w, _) = workspace();
    let r = run(
        tool("apply").unwrap(),
        &mut w,
        &json!({"why": "Test", "ops": ops}),
    );
    assert!(!r.text.contains("REFUSED"), "{}", r.text);
    check(&mut w)
}

pub fn says(found: &[String], what: &str) -> bool {
    found.iter().any(|l| l.contains(what))
}

fn look(key: &str, from: u32, to: u32) -> Value {
    json!({"do": "look", "look": key, "from": from, "to": to})
}

#[test]
fn a_calm_edit_has_nothing_to_say_but_its_dead_ends() {
    let found = after(json!([
        {"do": "zoom", "from": 4, "to": 9, "scale": 1.8, "follow": true},
        {"do": "text", "from": 1, "to": 4, "text": "The new board"},
    ]));
    let others: Vec<&String> = found
        .iter()
        .filter(|l| !l.starts_with("Nothing happens"))
        .collect();
    assert!(others.is_empty(), "{others:?}");
}

#[test]
fn two_change_overs_at_once_are_named_with_the_one_that_shows() {
    let found = after(json!([look("burn", 2, 8), look("melt", 6, 12)]));
    assert!(says(
        &found,
        "both change the picture from 6 to 8 s: only look1 shows"
    ));
    let apart = after(json!([look("burn", 2, 6), look("melt", 6, 12)]));
    assert!(!says(&apart, "both change the picture"));
}

#[test]
fn other_effects_of_one_place_may_run_together() {
    let found = after(json!([
        look("tilt", 2, 8),
        look("cloth", 2, 8),
        look("glow", 2, 8),
        look("film", 2, 8)
    ]));
    assert!(!says(&found, "only"), "{found:?}");
}

#[test]
fn reading_time_counts_in_the_finished_video() {
    let text = json!({"do": "text", "from": 1, "to": 4, "text": "Move cards between boards"});
    assert!(!says(&after(json!([text])), "shows for"));
    let fast = after(json!([text, {"do": "speed", "from": 0, "to": 5, "times": 3}]));
    assert!(says(
        &fast,
        "shows for 1 s, but reading 4 words takes about 1.8 s"
    ));
}

#[test]
fn words_are_not_read_from_a_picture_that_moves() {
    let text = json!({"do": "text", "from": 1, "to": 5, "text": "Move cards between boards"});
    assert!(says(
        &after(json!([text, look("tilt", 3, 9)])),
        "while look1 (tilt) moves the picture"
    ));
    assert!(!says(
        &after(json!([text, look("glow", 3, 9)])),
        "moves the picture"
    ));
    let two = json!({"do": "text", "from": 3, "to": 6, "text": "And back"});
    assert!(says(&after(json!([text, two])), "both have words to read"));
}

#[test]
fn a_cut_in_the_middle_of_a_word_is_found() {
    let found = after(json!([{"do": "cut", "from": 9, "to": 14}]));
    assert!(
        says(&found, "starts in the middle of the word \"the\""),
        "{found:?}"
    );
    let clean = after(json!([{"do": "cut", "from": 10, "to": 14}]));
    assert!(!says(&clean, "middle of the word"));
}

#[test]
fn restless_and_crowded_moments_are_found() {
    let zoom = |from, to| json!({"do": "zoom", "from": from, "to": to, "scale": 2, "follow": true});
    assert!(says(
        &after(
            json!([zoom(1, 4), {"do": "zoom", "from": 4.4, "to": 8, "scale": 1.8, "follow": true}])
        ),
        "goes in again at once"
    ));
    assert!(says(
        &after(json!([zoom(1, 4), look("tilt", 3, 9)])),
        "Two cameras at once"
    ));
    let four = after(json!([
        zoom(1, 6), look("magnifier", 1, 6), look("jelly", 2, 6),
        {"do": "text", "from": 2, "to": 6, "text": "Look"},
    ]));
    assert!(
        says(&four, "4 things ask for attention at once from 2 to 6 s"),
        "{four:?}"
    );
    let cuts = after(json!([
        look("silk", 1, 2),
        look("cube", 5, 6),
        look("dust", 9, 11)
    ]));
    assert!(says(&cuts, "3 different ways"));
}

#[test]
fn a_block_in_a_part_that_was_cut_out_is_found() {
    let found = after(json!([
        {"do": "text", "from": 21, "to": 24, "text": "Hello"},
        {"do": "cut", "from": 20, "to": 25},
    ]));
    assert!(says(
        &found,
        "text look0 lies wholly in a part that is cut out"
    ));
}

#[test]
fn dead_time_is_found_until_it_is_cut_or_sped_up() {
    assert!(says(&after(json!([look("glow", 1, 2)])), "Nothing happens"));
    let quick = json!([{"do": "speed", "from": 12, "to": 30, "times": 8}, {"do": "cut", "from": 0, "to": 11}]);
    assert!(!says(&after(quick), "Nothing happens"));
}

#[test]
fn a_free_text_is_checked_for_what_only_it_can_do_wrong() {
    let text = |words: Value| json!([{"do": "text", "from": 1, "to": 3, "text": "Boards for all", "words": words}]);
    let slow = after(text(
        json!({"from": {"alpha": 0}, "steps": [{"secs": 1.9}]}),
    ));
    assert!(says(&slow, "stands still and clear for only"), "{slow:?}");
    let off = after(text(json!({"spot": {"at": [0.95, 0.5]}})));
    assert!(says(&off, "runs out of the picture"), "{off:?}");
    let good = after(text(json!({"style": "tight", "motion": "line-up"})));
    assert!(!says(&good, "look0"), "{good:?}");
    let ground = json!([{"do": "text", "from": 4, "to": 6, "text": "Boards", "words": {"style": "poster-red"}}]);
    assert!(says(&after(ground), "while there is a click"));
}

#[test]
fn a_text_that_is_still_there_when_the_next_one_comes_is_found() {
    let words = |at: [f32; 2]| json!({"spot": {"at": at, "wide": 0.6}, "face": {"size": 0.2}});
    let found = |to: f32, at: [f32; 2]| {
        after(json!([
            {"do": "text", "from": 1, "to": to, "text": "Another beach", "words": words([0.5, 0.4])},
            {"do": "text", "from": 4, "to": 8, "text": "Tide", "words": words(at)}
        ]))
    };
    let over = "Let look0 end before look1 comes";
    assert!(says(&found(4.5, [0.5, 0.45]), over));
    assert!(!says(&found(4.0, [0.5, 0.45]), over), "one after the other");
    assert!(!says(&found(4.5, [0.5, 0.85]), over), "each has its place");
}

#[test]
fn captions_over_a_drawing_that_fills_the_picture_are_named() {
    let drawing = |much: u32| json!({"do": "graphic", "from": 2, "to": 8, "like": "bars", "art": {"behind": {"tone": "ground", "much": much}}});
    let caption = json!({"do": "caption", "from": 3, "to": 5, "text": "And this is said"});
    let found = after(json!([drawing(1), caption]));
    assert!(says(&found, "Captions lie over"), "{found:?}");
    let through = after(json!([drawing(0), caption]));
    assert!(!says(&through, "Captions lie over"), "{through:?}");
}
