use super::*;

fn block(id: &str, look: &str, start_ms: u32, end_ms: u32) -> Look {
    serde_json::from_value(serde_json::json!({
        "id": id, "look": look, "start_ms": start_ms, "end_ms": end_ms
    }))
    .unwrap()
}

fn ids(looks: &[Look], out_ms: u32) -> Vec<&str> {
    let all = live_at(looks, out_ms, 10_000);
    all.iter().map(|l| l.look.id.as_str()).collect()
}

#[test]
fn a_look_is_on_from_its_first_moment_until_just_before_its_end() {
    let looks = [block("look0", "tilt", 1000, 3000)];
    assert!(ids(&looks, 999).is_empty());
    assert_eq!(ids(&looks, 1000), ["look0"]);
    assert_eq!(ids(&looks, 2999), ["look0"]);
    assert!(ids(&looks, 3000).is_empty());
    let l = live_at(&looks, 1500, 10_000)[0];
    assert_eq!((l.run, l.len, l.open), (0.5, 2.0, (false, false)));
}

#[test]
fn looks_of_different_kinds_are_on_together_in_the_order_they_are_drawn() {
    let looks = [
        block("look0", "sunlight", 0, 5000),
        block("look1", "circle", 0, 5000),
        block("look2", "tilt", 0, 5000),
    ];
    assert_eq!(ids(&looks, 100), ["look2", "look1", "look0"]);
}

#[test]
fn several_of_a_kind_are_on_together_and_the_higher_row_is_drawn_last() {
    let mut whole = block("look0", "sunlight", 0, 0);
    whole.whole = true;
    whole.layer = 9;
    let mut high = block("look1", "glow", 0, 5000);
    high.layer = 1;
    let low = block("look2", "film", 0, 5000);
    let looks = [whole, high, low];
    assert_eq!(ids(&looks, 100), ["look0", "look2", "look1"]);
    assert_eq!(ids(&looks, 6000), ["look0"]);
    let same = [
        block("look0", "glow", 0, 5000),
        block("look1", "glow", 0, 5000),
    ];
    assert_eq!(ids(&same, 100), ["look0", "look1"]);
}

#[test]
fn only_the_topmost_change_over_is_on() {
    let mut high = block("look0", "burn", 0, 5000);
    high.layer = 1;
    let low = block("look1", "whip", 0, 5000);
    let light = block("look2", "glow", 0, 5000);
    let looks = [high, low, light];
    assert_eq!(ids(&looks, 100), ["look0", "look2"]);
    assert_eq!(cut_at(&looks, 100).unwrap().look.id, "look0");
    let same = [
        block("look0", "burn", 0, 5000),
        block("look1", "whip", 0, 5000),
        block("look2", "melt", 0, 5000),
    ];
    assert_eq!(ids(&same, 100), ["look2"]);
}

#[test]
fn a_block_that_touches_the_end_of_the_video_does_not_leave_there() {
    let looks = [
        block("look0", "tilt", 0, 4000),
        block("look1", "tilt", 6000, 10_000),
    ];
    let edge = |ms: u32| live_at(&looks, ms, 10_000)[0].edge(1.0);
    assert_eq!((edge(0), edge(9999)), (1.0, 1.0));
    assert!((edge(3500) - 0.5).abs() < 1e-3);
    assert_eq!(edge(6000), 0.0);
}

#[test]
fn unknown_looks_and_change_overs_for_the_whole_video_are_nothing() {
    let mut cut = block("look0", "push", 0, 0);
    cut.look = catalog_cut();
    cut.whole = true;
    let looks = [cut, block("look1", "from-the-future", 0, 5000)];
    assert!(ids(&looks, 100).is_empty());
}

fn catalog_cut() -> String {
    let looks = &crate::export::looks::catalog::catalog().looks;
    looks
        .iter()
        .find(|e| e.place == Place::Cut)
        .unwrap()
        .key
        .clone()
}

#[test]
fn the_change_over_is_found_among_the_others() {
    let looks = [
        block("look0", "tilt", 0, 5000),
        block("look1", &catalog_cut(), 1000, 1800),
    ];
    assert!(cut_at(&looks, 900).is_none());
    assert_eq!(cut_at(&looks, 1000).unwrap().look.id, "look1");
    assert!(cut_at(&looks, 1800).is_none());
}

fn on_red(id: &str, start_ms: u32, end_ms: u32) -> Look {
    let mut look = block(id, "free-text", start_ms, end_ms);
    let words = serde_json::json!({"text": "Paid.", "behind": {"tone": "#d94425"}});
    look.words = Some(serde_json::from_value(words).unwrap());
    look
}

#[test]
fn words_on_a_flat_colour_are_there_from_their_first_moment_to_their_last() {
    let looks = [on_red("look0", 1000, 2000)];
    let show = |ms| live_at(&looks, ms, 10_000)[0].edge(0.06);
    assert_eq!((show(1000), show(1990)), (1.0, 1.0));
}

#[test]
fn a_change_over_next_to_a_flat_colour_does_not_go_back_to_the_clip() {
    let cut = block("look1", "made-cut", 2000, 2700);
    let open = |others: &[Look]| {
        let looks = [&[cut.clone()], others].concat();
        let all = live_at(&looks, 2300, 10_000);
        all.iter().find(|l| l.look.id == "look1").unwrap().open
    };
    assert_eq!(open(&[]), (false, false));
    assert_eq!(open(&[on_red("look0", 2700, 3000)]), (false, true));
    assert_eq!(open(&[on_red("look0", 1000, 2000)]), (true, false));
    assert_eq!(open(&[on_red("look0", 2800, 3000)]), (false, false));
}

fn drawn(id: &str, start_ms: u32, end_ms: u32, much: f32) -> Look {
    let mut look = block(id, "graphic", start_ms, end_ms);
    let art = serde_json::json!({"behind": {"tone": "ground", "much": much}});
    look.art = Some(serde_json::from_value(art).unwrap());
    look
}

#[test]
fn the_ground_of_a_drawing_stays_between_two_of_them() {
    let open = |looks: &[Look], ms| live_at(looks, ms, 10_000)[0].open;
    let alone = [drawn("look0", 1000, 2000, 1.0)];
    assert_eq!(open(&alone, 1500), (false, false));
    let two = [
        drawn("look0", 1000, 2000, 1.0),
        drawn("look1", 2000, 3000, 1.0),
    ];
    assert_eq!(open(&two, 1500), (false, true));
    assert_eq!(open(&two, 2500), (true, false));
    let thin = [
        drawn("look0", 1000, 2000, 1.0),
        drawn("look1", 2000, 3000, 0.5),
    ];
    assert_eq!(open(&thin, 1500), (false, false));
    let first = [drawn("look0", 0, 2000, 1.0)];
    assert_eq!(open(&first, 500), (true, false));
}

#[test]
fn a_drawing_or_a_text_is_cut_hard_when_it_says_so() {
    let open = |look: Look| live_at(&[look], 1500, 10_000)[0].open;
    let art = |own: serde_json::Value| {
        let mut look = drawn("look0", 1000, 2000, 1.0);
        look.art = Some(serde_json::from_value(own).unwrap());
        open(look)
    };
    let none = serde_json::json!({"how": "none"});
    assert_eq!(art(serde_json::json!({"come": none})), (true, false));
    assert_eq!(art(serde_json::json!({"go": none})), (false, true));
    assert_eq!(
        art(serde_json::json!({"go": {"how": "up"}})),
        (false, false)
    );
    let text = |own: serde_json::Value| {
        let mut look = block("look0", "free-text", 1000, 2000);
        look.words = Some(serde_json::from_value(own).unwrap());
        open(look)
    };
    assert_eq!(text(serde_json::json!({"text": "Now"})), (true, true));
    let moved = serde_json::json!({"text": "Now", "from": {"y": 1}, "steps": [
        {"to": {}}, {"end": true, "to": {"alpha": 0}}
    ]});
    assert_eq!(text(moved), (false, false));
}
