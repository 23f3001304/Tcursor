use super::ring::Ring;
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
    let ties = Default::default();
    sheet(&mut pen, &l, None, (None, &Default::default()), ties);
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
fn close_letters_leave_the_words_apart_also_around_a_word_in_stars() {
    let wide = |text: &str, space: f32| {
        placed(json!({"text": text, "size": 100, "space": space, "star": {"size": 1}})).wide()
    };
    let (plain, star) = ("a new sound here", "a *new sound* here");
    assert!((wide(plain, -0.04) - wide(star, -0.04)).abs() < 2.0);
    // Three gaps keep their width, so only the letters come closer.
    let letters = plain.replace(' ', "").len() as f32;
    let closer = wide(star, 0.0) - wide(star, -0.04);
    assert!(closer < (letters + 1.0) * 4.0, "{closer}");
}

#[test]
fn heavy_letters_set_close_do_not_touch() {
    let slits = |text: &str, weight: u16, space: f32| {
        let part = json!({"text": text, "size": 100, "weight": weight, "space": space});
        let mut all = Vec::new();
        for p in placed(part).all {
            let text = &p.block.text;
            let ink = |i: usize| {
                let (l, g) = (&text.letters[i], text.signs[i].glyph.ink);
                [l.x + g[0], l.x + g[2]]
            };
            for w in &text.words {
                let next = w.letters.clone().skip(1);
                all.extend(next.map(|i| ink(i)[0] - ink(i - 1)[1]));
            }
        }
        all
    };
    for (text, weight) in [
        ("corners surprise", 900),
        ("FELL IN", 1000),
        ("MINUTES", 1000),
    ] {
        let all = slits(text, weight, -0.08);
        assert!(all.iter().all(|s| *s > 0.027), "{text}: {all:?}");
    }
    // Letters that reach over each other in their font still do.
    let over = ["AV", "To", "LT", "Ty", "Vo", "Wa"]
        .map(|t| (slits(t, 700, 0.0)[0], slits(t, 700, -0.03)[0]));
    let over: Vec<_> = over
        .into_iter()
        .filter(|(usual, _)| *usual < -0.02)
        .collect();
    assert!(!over.is_empty());
    assert!(
        over.iter()
            .all(|(usual, close)| (usual - 0.03 - close).abs() < 1e-3),
        "{over:?}"
    );
}

fn places(all: &Laid) -> Vec<[f32; 2]> {
    let spots = all.all.iter().flat_map(|p| &p.block.spots);
    spots.map(|s| [s.x, s.wide]).collect()
}

#[test]
fn a_cut_runs_through_the_letters_by_their_place() {
    let part = |stretch: Value| json!({"text": "nnnnn", "size": 100, "stretch": stretch});
    let plain = places(&placed(part(json!(90))));
    let run = places(&placed(part(json!("40 + 100 * u"))));
    assert!(run.windows(2).all(|w| w[1][1] > w[0][1] + 2.0), "{run:?}");
    // They follow each other as before, and the line stays in the middle.
    let gap = |all: &[[f32; 2]], i: usize| all[i + 1][0] - all[i][0] - all[i][1];
    assert!((0..4).all(|i| (gap(&run, i) - gap(&plain, i)).abs() < 0.05));
    let middle = |all: &[[f32; 2]]| all[0][0] + all[4][0] + all[4][1];
    assert!((middle(&run) - middle(&plain)).abs() < 0.1);
    assert_eq!(places(&placed(part(json!("90")))), plain);
}

#[test]
fn the_width_of_letters_can_be_led_by_keys() {
    let keys = json!({"text": "nnnn", "size": 100, "stretch": [[0, 50], [2, 150]]});
    let art = art(keys);
    let at = |t: f32| long(&art.parts[0], &Live::of(&art, t, LONG));
    assert!(at(2.0) > at(0.0) * 1.5, "{} {}", at(0.0), at(2.0));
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

#[test]
fn words_run_around_a_ring_and_close_when_they_are_nearly_as_long_as_the_way_round() {
    let part = |ring: f32| json!({"text": "new and free new and free ", "size": 100, "x": 800, "y": 450, "ring": ring});
    let straight = placed(part(0.0));
    let round = |ring: f32| Ring::of(&straight, ring).unwrap();
    let wide = straight.wide();
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.5;
    assert!(Ring::of(&straight, 0.0).is_none());
    // The middle of the line stands on top, or on the ground for a ring below 0, and goes on to the right.
    assert!(near(round(900.0).at([0.0, 0.0]), [0.0, -900.0]));
    assert!(near(round(-900.0).at([0.0, 0.0]), [0.0, 900.0]));
    assert!(round(900.0).at([50.0, 0.0])[0] > 40.0);
    assert!(round(-900.0).at([50.0, 0.0])[0] > 40.0);
    // One that fits nearly has the same gap at its ends as between two words.
    let ring = round(wide / std::f32::consts::TAU);
    let [a, b] = [ring.at([-wide / 2.0, 0.0]), ring.at([wide / 2.0, 0.0])];
    let gap = (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!((20.0..40.0).contains(&gap), "{gap}");
    // Nothing is lost on the way, and every letter is as large as before.
    assert_eq!(many(part(900.0), 1.0), many(part(0.0), 1.0));
}
