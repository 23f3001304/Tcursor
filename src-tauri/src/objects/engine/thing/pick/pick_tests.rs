use super::*;

type Box = [usize; 4];

fn look([l, t, r, b]: Box, score: f32) -> Look {
    let on = |i: usize| (l..r).contains(&(i % MASK)) && (t..b).contains(&(i / MASK));
    Look {
        mask: (0..MASK * MASK)
            .map(|i| if on(i) { 8.0 } else { -8.0 })
            .collect(),
        score,
        note: vec![score],
    }
}

// The same with a second edge that the model is not sure about.
fn unclear(own: Box, far: Box, score: f32) -> Look {
    let mut l = look(own, score);
    let wide = look(far, score);
    let all = l.mask.iter_mut().zip(&wide.mask);
    all.for_each(|(v, w)| *v = if *v < 0.0 && *w > 0.0 { -0.5 } else { *v });
    l
}

fn at(x: usize, y: usize) -> [f32; 2] {
    [x, y].map(|v| (v as f32 + 0.5) / MASK as f32)
}

fn sides(l: &Look) -> Box {
    Shape::of(&l.mask, &[]).unwrap().sides
}

const PART: Box = [100, 100, 120, 130];
const THING: Box = [60, 80, 160, 140];

fn clicked(all: Vec<Look>, page: bool, again: impl Fn(Box) -> Look) -> Option<Look> {
    let scene = Scene {
        clicks: &[at(110, 110)],
        page,
        wide: 16.0 / 9.0,
    };
    whole(all, &scene, |b| Ok(again(b))).unwrap()
}

// As the real model answers for a click on the door of a car.
#[test]
fn a_click_on_a_part_means_the_whole_thing() {
    let all = vec![
        look(PART, 0.87),
        look(PART, 0.79),
        look(PART, 0.79),
        look(THING, 0.29),
    ];
    let got = clicked(all, false, |b| look(b, 0.98)).unwrap();
    assert_eq!((sides(&got), got.score), (THING, 0.98), "the second answer");
}

#[test]
fn what_is_behind_everything_is_no_thing() {
    let all = vec![look(PART, 0.8), look([0, 0, 250, 250], 0.9)];
    assert_eq!(sides(&clicked(all, false, |b| look(b, 0.9)).unwrap()), PART);
}

#[test]
fn a_very_clear_part_is_only_left_for_a_clear_whole() {
    let all = |edge: Box| vec![look(PART, 0.98), unclear(THING, edge, 0.4)];
    let near = clicked(all([59, 79, 161, 141]), false, |b| look(b, 0.9)).unwrap();
    assert_eq!(sides(&near), THING);
    let far = clicked(all([40, 60, 180, 160]), false, |b| look(b, 0.9)).unwrap();
    assert_eq!(sides(&far), PART);
}

#[test]
fn a_second_answer_that_loses_something_is_not_taken() {
    let all = vec![look(PART, 0.5), look(THING, 0.9)];
    let got = clicked(all, false, |[l, t, r, b]| look([l, t, r - 20, b], 0.9)).unwrap();
    assert_eq!((sides(&got), got.score), (THING, 0.9));
    let all = vec![look(PART, 0.5), look(THING, 0.9)];
    let got = clicked(all, false, |[l, t, r, b]| look([l + 2, t, r, b], 0.95)).unwrap();
    assert_eq!((sides(&got)[0], got.score), (THING[0] + 2, 0.95));
}

#[test]
fn every_click_has_to_be_on_it() {
    let scene = Scene {
        clicks: &[at(110, 110), at(150, 90)],
        page: false,
        wide: 1.0,
    };
    // The last answer is the whole picture, so it is one of the others.
    let all = vec![
        look(PART, 0.9),
        look(THING, 0.6),
        look([0, 0, 256, 256], 0.9),
    ];
    let got = whole(all, &scene, |b| Ok(look(b, 0.5))).unwrap().unwrap();
    assert_eq!(sides(&got), THING);
}

#[test]
fn on_a_page_the_smallest_card_is_meant() {
    let all = vec![
        look(PART, 0.9),
        look(THING, 0.95),
        look([20, 20, 200, 200], 0.9),
    ];
    let got = clicked(all, true, |b| look(b, 0.9)).unwrap();
    assert_eq!(sides(&got), PART, "a button on a card");
}

#[test]
fn the_bar_of_a_window_is_the_window() {
    let (bar, window) = ([40, 104, 200, 116], [40, 104, 200, 220]);
    let all = vec![
        look([109, 108, 112, 112], 0.9),
        look(bar, 0.95),
        look(window, 0.4),
    ];
    let got = clicked(all, true, |b| look(b, 0.9)).unwrap();
    assert_eq!(sides(&got), window);
}

#[test]
fn nothing_is_nothing() {
    let none = || look([0, 0, 0, 0], 0.9);
    assert_eq!(clicked(vec![none(), none()], false, |b| look(b, 1.0)), None);
    let all = vec![look(PART, 0.4), none()];
    assert_eq!(sides(&clicked(all, true, |_| none()).unwrap()), PART);
    let all = vec![look(PART, 0.9)];
    let scene = Scene {
        clicks: &[at(1, 1)],
        page: false,
        wide: 1.0,
    };
    let why = whole(all, &scene, |_| Err("gone".into()));
    assert_eq!(why, Err("gone".into()));
}
