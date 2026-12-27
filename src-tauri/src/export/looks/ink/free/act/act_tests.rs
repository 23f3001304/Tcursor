use super::at::*;
use super::*;
use crate::edit::words::ink::Case;
use crate::edit::words::patched;
use crate::export::looks::ink::free::set::said::read;
use serde_json::{json, Value};

fn words(v: Value) -> Words {
    patched(&Words::default(), &v).unwrap()
}

fn set(w: &Words) -> Set {
    Set::of(&read(&w.text, Case::Typed), w, [1600.0, 900.0])
}

fn text(steps: Value) -> Words {
    let from = json!({"y": 2, "alpha": 0});
    words(json!({"text": "One *two* three", "from": from, "steps": steps}))
}

const LETTER: usize = By::Letter as usize;
const WORD: usize = By::Word as usize;

#[test]
fn letters_come_one_after_the_other_and_rest() {
    let w = text(json!([{"secs": 0.5, "spread": 1.0}]));
    let (s, set) = (Score::of(&w, &set(&w), 4.0, 0), set(&w));
    let last = set.bits.len() - 1;
    let alpha = |i: usize, t: f32| s.at(i, t)[LETTER].0[ALPHA];
    assert_eq!((alpha(0, 0.0), alpha(0, 0.5)), (0.0, 1.0));
    assert_eq!((alpha(last, 0.99), alpha(last, 1.5)), (0.0, 1.0));
    assert_eq!(s.at(last, 3.0)[LETTER].0[Y], 0.0);
    assert!((s.come - 1.5).abs() < 1e-5 && s.go == 4.0);
}

#[test]
fn a_step_from_the_end_is_over_at_the_end() {
    let w = text(json!([
        {"secs": 0.2, "spread": 0.0},
        {"end": true, "secs": 0.5, "spread": 0.5, "to": {"x": 3}}
    ]));
    let own = set(&w);
    let s = Score::of(&w, &own, 6.0, 0);
    let last = own.bits.len() - 1;
    assert!((s.go - 5.0).abs() < 1e-5);
    assert_eq!(s.at(0, 4.99)[LETTER].0[X], 0.0);
    assert!((s.at(last, 6.0)[LETTER].0[X] - 3.0).abs() < 1e-4);
}

#[test]
fn a_block_that_is_too_short_makes_everything_quicker() {
    let w = text(json!([
        {"secs": 1.0, "spread": 1.0},
        {"end": true, "secs": 1.0, "spread": 1.0, "to": {"alpha": 0}}
    ]));
    let own = set(&w);
    let s = Score::of(&w, &own, 1.0, 0);
    let last = own.bits.len() - 1;
    assert!((s.come - 0.5).abs() < 1e-4 && (s.go - 0.5).abs() < 1e-4);
    assert!(s.at(last, 0.5)[LETTER].0[ALPHA] > 0.99);
    assert!(s.at(last, 1.0)[LETTER].0[ALPHA] < 0.01);
}

#[test]
fn who_is_not_taken_in_is_there_from_the_start() {
    let w = text(json!([{"who": "accent", "by": "word"}]));
    let (s, own) = (Score::of(&w, &set(&w), 4.0, 0), set(&w));
    for (i, b) in own.bits.iter().enumerate() {
        let hidden = s.at(i, 0.0).iter().any(|a| a.0[ALPHA] < 1.0);
        assert_eq!(hidden, b.accent, "{i}");
    }
}

#[test]
fn a_later_step_of_another_kind_takes_over() {
    let w = text(json!([
        {"secs": 0.1, "spread": 0.0, "to": {"size": 1.5}},
        {"at": 1.0, "secs": 0.5, "spread": 0.0, "by": "word", "to": {"turn": 20}}
    ]));
    let own = set(&w);
    let s = Score::of(&w, &own, 4.0, 0);
    assert_eq!(s.at(0, 0.5)[LETTER].0[SIZE], 1.5);
    let done = s.at(0, 2.0);
    assert_eq!((done[LETTER].0[SIZE], done[WORD].0[TURN]), (1.0, 20.0));
}

#[test]
fn orders_say_who_is_first() {
    let first = |o: Order| {
        let all: Vec<f32> = (0..5).map(|i| turn(o, i, 5, 0)).collect();
        assert!(all.iter().all(|v| (0.0..=1.0).contains(v)), "{all:?}");
        let least = all.iter().copied().fold(1.0, f32::min);
        all.iter().position(|v| *v == least).unwrap()
    };
    assert_eq!((first(Order::First), first(Order::Last)), (0, 4));
    assert_eq!((first(Order::Middle), first(Order::Edges)), (2, 0));
    assert_eq!(turn(Order::Last, 0, 1, 0), 1.0);
}

#[test]
fn every_way_starts_at_nothing_and_ends_at_rest() {
    let all = json!(["smooth", "even", "in", "out", "snap", "over", "spring", "bounce", "ticks"]);
    let all: Vec<crate::edit::words::motion::Ease> = serde_json::from_value(all).unwrap();
    for e in all {
        assert_eq!((ease(e, 0.0), ease(e, 1.0)), (0.0, 1.0), "{e:?}");
        let near = |a: f32, b: f32| (ease(e, a) - ease(e, b)).abs() < 0.03;
        assert!(near(0.9999, 1.0), "{e:?} jumps at its end");
        let calm = (0..=400).all(|i| (-0.2..1.6).contains(&ease(e, i as f32 / 400.0)));
        assert!(calm, "{e:?}");
    }
}

#[test]
fn waves_never_stop_and_only_move_who_they_are_for() {
    let w =
        words(json!({"text": "One *two*", "waves": [{"what": "y", "much": 0.5, "who": "accent"}]}));
    let own = set(&w);
    let s = Score::of(&w, &own, 60.0, 0);
    let most = |i: usize| {
        let y = |t: i32| s.at(i, 40.0 + t as f32 * 0.05)[LETTER].0[Y].abs();
        (0..60).map(y).fold(0.0, f32::max)
    };
    assert!(most(0) == 0.0 && most(own.bits.len() - 1) > 0.45);
}

#[test]
fn chance_spreads_a_distance_to_both_sides() {
    let p = serde_json::from_value(json!({"x": 4, "chance": 1, "size": 0.5})).unwrap();
    let all: Vec<f32> = (0..60)
        .map(|i| At::of(&p, Around::Middle, i, 0).0[X])
        .collect();
    assert!(all.iter().any(|x| *x > 1.0) && all.iter().any(|x| *x < -1.0));
    assert!(all.iter().all(|x| x.abs() <= 4.0));
    assert_eq!(At::of(&p, Around::Middle, 3, 0).0[SIZE], 0.5);
}

#[test]
fn words_are_named_by_what_they_say() {
    let who = json!(["grow", "FALL!"]);
    let w =
        words(json!({"text": "Grow then fall", "play": [{"by": "word", "who": who, "y": "1"}]}));
    let set = set(&w);
    let s = Score::of(&w, &set, 4.0, 0);
    for (i, b) in set.bits.iter().enumerate() {
        let wanted = if b.word == 1 { 0.0 } else { 1.0 };
        assert_eq!(s.at(i, 1.0)[WORD].0[Y], wanted, "{}", b.word);
    }
}

#[test]
fn a_letter_knows_its_word_and_a_word_its_line() {
    let of = |by: &str, x: &str| -> Vec<f32> {
        let w = words(json!({"text": "ab cde\nfg", "play": [{"by": by, "x": x}]}));
        let set = set(&w);
        let s = Score::of(&w, &set, 4.0, 0);
        let kind = if by == "word" { WORD } else { LETTER };
        (0..set.bits.len())
            .map(|i| s.at(i, 1.0)[kind].0[X])
            .collect()
    };
    assert_eq!(of("letter", "j"), [0.0, 1.0, 0.0, 1.0, 2.0, 0.0, 1.0]);
    assert_eq!(of("letter", "jn"), [2.0, 2.0, 3.0, 3.0, 3.0, 2.0, 2.0]);
    assert_eq!(of("word", "j"), [0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0]);
    assert_eq!(of("word", "jn"), [2.0, 2.0, 2.0, 2.0, 2.0, 1.0, 1.0]);
}
