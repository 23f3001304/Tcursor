use super::*;
use crate::ai::context::items::tests::doc;
use crate::ai::context::take::tests::{ev, take};
use crate::events::model::EventKind::Down;

fn scene() -> Take {
    let mut t = take(60_000, vec![ev(4_000, Down, 960, 540)]);
    t.doc = doc();
    t
}
fn ask(text: &str) -> AiAsk {
    AiAsk {
        text: text.into(),
        at_ms: 12_300,
        selected: vec!["z1".into()],
    }
}

#[test]
fn the_request_comes_last_with_the_playhead_and_what_is_picked() {
    let t = scene();
    let a = ask("make this\n zoom slower");
    let items = Items::of(&t.doc, t.dur_ms, &a.selected);
    let b = brief(&t, &items, Some(&a), &[]);
    assert!(b.user.starts_with("clip 60.0s"));
    assert!(b
        .user
        .contains("\n\nALREADY IN THE EDIT\nt1 0.0-3.0s title"));
    assert!(b.user.contains("follows the pointer (picked)"));
    assert!(b
        .user
        .ends_with("playhead: 12.3s\npicked: z1\nREQUEST: make this zoom slower"));
}

#[test]
fn without_a_request_nothing_speaks_of_one() {
    let t = take(9_000, vec![]);
    let b = brief(&t, &Items::default(), None, &[1_000]);
    assert_eq!(
        b.user,
        "clip 9.0s, screen 1920x1080\n0.0-9.0s quiet\n\nframe 1 at 1.0s"
    );
}

#[test]
fn a_playhead_past_the_end_and_an_endless_request_are_brought_back() {
    let t = take(9_000, vec![]);
    let b = brief(
        &t,
        &Items::default(),
        Some(&ask(&"please ".repeat(400))),
        &[],
    );
    assert!(b.user.contains("playhead: 9.0s\npicked: nothing"));
    let words = b.user.split("REQUEST: ").nth(1).unwrap();
    assert!(words.chars().count() <= ASK_MAX + 3);
}

#[test]
fn even_the_longest_recording_with_pictures_fits_the_window() {
    let events = (0..7_200).map(|i| ev(i * 1_000, Down, 100, 100)).collect();
    let mut t = take(7_200_000, events);
    t.typing = (0..7_200)
        .flat_map(|i| [i * 1_000, i * 1_000 + 90])
        .collect();
    let seen: Vec<u32> = (0..16).map(|i| i * 1_000).collect();
    let b = brief(&t, &Items::default(), Some(&ask("cut it")), &seen);
    assert!(
        (20_000..=budget::MAX_WINDOW).contains(&b.window),
        "{}",
        b.window
    );
    let used = budget::tokens(&b.system)
        + budget::tokens(&b.user)
        + 16 * budget::IMAGE_TOKENS
        + budget::ANSWER_TOKENS;
    assert!(used <= b.window, "{used}");
    assert!(b.user.contains("7199.0s"));
    assert!(b.user.ends_with("REQUEST: cut it"));
}
