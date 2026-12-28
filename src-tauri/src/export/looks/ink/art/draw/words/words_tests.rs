use super::set::Put;
use super::*;
use crate::edit::art::{patched, Art};
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::part::sheet;
use crate::export::looks::ink::pen::{Ink, Page, Pen};
use serde_json::{json, Value};

const LONG: f32 = 8.0;

fn art(part: Value) -> Art {
    let mut part = part;
    part["kind"] = json!("words");
    patched(&Art::default(), &json!({ "parts": [part] })).unwrap()
}

fn drawn(part: Value, t: f32) -> Ink {
    let art = art(part);
    let flat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut pen = Pen::new(Page::of([1600.0, 900.0], flat));
    let l = Live::of(&art, t, LONG);
    sheet(&mut pen, &l, None, None, &Default::default());
    pen.done()
}

fn many(part: Value, t: f32) -> usize {
    drawn(part, t).quads.len()
}

fn placed(part: Value) -> Laid {
    let art = art(part);
    laid(&art.parts[0], &Live::of(&art, 1.0, LONG), 1.0)
}

#[test]
fn letters_are_typed_one_after_the_other_and_stay_where_they_are() {
    let part = json!({"text": "It writes by itself", "x": 800, "y": 450, "come": {"how": "type", "secs": 2}});
    assert_eq!(many(part.clone(), 0.0), 0);
    let whole = drawn(part.clone(), 3.0).quads;
    let mut last = 0;
    for i in 0..=40 {
        let now = drawn(part.clone(), i as f32 / 20.0).quads;
        assert!(now.len() >= last);
        assert_eq!(now[..], whole[..now.len()]);
        last = now.len();
    }
    assert_eq!(last, whole.len());
}

#[test]
fn what_is_deleted_goes_from_its_end() {
    let part = json!({"text": "Not this", "go": {"how": "type", "secs": 1}});
    let whole = drawn(part.clone(), 3.0).quads;
    let half = drawn(part.clone(), LONG - 0.5).quads;
    assert!(!half.is_empty() && half.len() < whole.len());
    assert_eq!(half[..], whole[..half.len()]);
    assert_eq!(many(part, LONG), 0);
}

#[test]
fn a_caret_stands_while_it_types_and_blinks_afterwards() {
    let part = |caret: f32| json!({"text": "Hello", "caret": caret, "come": {"how": "type", "at": 1, "secs": 2}});
    let more = |t: f32| many(part(1.0), t) - many(part(0.0), t);
    assert!((0..20).all(|i| more(1.05 + i as f32 * 0.09) == 1));
    let rests: Vec<usize> = (0..40).map(|i| more(3.5 + i as f32 * 0.05)).collect();
    assert!(rests.contains(&0) && rests.contains(&1));
    // An empty field has one too.
    let empty = json!({"text": "", "caret": 1, "size": 60});
    assert_eq!(many(empty, 0.1), 1);
}

#[test]
fn words_come_one_after_the_other_and_leave_so() {
    let part = json!({
        "text": "one two three",
        "come": {"how": "soft", "secs": 0.3, "each": 0.5},
        "go": {"how": "fade", "secs": 0.3, "each": 0.5}
    });
    let seen: Vec<usize> = [0.0, 0.4, 0.9, 2.0].map(|t| many(part.clone(), t)).into();
    assert_eq!(seen, [0, 3, 6, 11]);
    let left: Vec<usize> = [1.5, 1.2, 0.7, 0.2]
        .map(|t| many(part.clone(), LONG - t))
        .into();
    assert_eq!(left, [11, 11, 8, 5]);
}

#[test]
fn words_in_stars_have_letters_of_their_own_and_stand_on_the_same_line() {
    let plain = placed(json!({"text": "all of it", "size": 100}));
    let mixed = placed(
        json!({"text": "all *of* it", "size": 100, "star": {"font": "italic", "size": 1.2}}),
    );
    let stars: Vec<bool> = mixed.all.iter().map(|p| p.star).collect();
    assert_eq!(stars, [false, true, false]);
    assert_eq!(mixed.words(), plain.words());
    let ground = |p: &Put| {
        let b = &p.block;
        b.spots[0].y + p.at[1] + b.text.style.face().drop * b.size
    };
    let first = ground(&mixed.all[0]);
    assert!(mixed.all.iter().all(|p| (ground(p) - first).abs() < 0.5));
    let x: Vec<f32> = mixed.all.iter().map(|p| p.block.spots[0].x).collect();
    assert!(x.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn stars_mean_nothing_without_a_look_for_them() {
    let all = placed(json!({"text": "3 * 4", "size": 100}));
    let said = all.all.iter().map(|p| p.block.spots.len()).sum::<usize>();
    assert_eq!(said, 3);
}

#[test]
fn both_kinds_of_words_stand_at_the_same_side_and_within_their_room() {
    for side in ["left", "middle", "right"] {
        for star in [Value::Null, json!({"weight": 900})] {
            let part = json!({
                "text": "Words that need more than one line to be said", "size": 120,
                "side": side, "w": 700, "h": 420, "star": star
            });
            let all = placed(part);
            let mut on = [f32::MAX, f32::MIN];
            for p in &all.all {
                let [a, b] = p.block.span(0..p.block.spots.len());
                on = [on[0].min(a + p.at[0]), on[1].max(b + p.at[0])];
            }
            let near = |v: f32, to: f32| (v - to).abs() < 12.0;
            assert!(all.wide() <= 705.0, "{side}: {}", all.wide());
            match side {
                "left" => assert!(near(on[0], 0.0), "{on:?}"),
                "right" => assert!(near(on[1], 0.0), "{on:?}"),
                _ => assert!(near(on[0] + on[1], 0.0), "{on:?}"),
            }
        }
    }
}

#[test]
fn a_felt_pen_runs_over_the_words_in_stars() {
    let star = json!({"mark": "#ffd84d", "at": 1, "secs": 1});
    let part = json!({"text": "read *this* first", "size": 100, "star": star});
    let plain = many(json!({"text": "read this first", "size": 100}), 0.5);
    let more = |t: f32| many(part.clone(), t) - plain;
    assert_eq!([0.5, 1.5, 3.0].map(more), [0, 1, 1]);
}
