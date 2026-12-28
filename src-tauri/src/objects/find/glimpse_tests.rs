use super::*;
use crate::objects::fake::{thing, Place, H, W};
use crate::objects::job;

#[test]
fn a_click_shows_the_shape_that_would_be_found() {
    let Some(p) = Place::new("glimpse").with(30, |i| Some((60.0 + i as f32 * 2.0, 90.0))) else {
        return;
    };
    let look = |o: &Object| job::glimpse(&p.0, &p.1, o, false, &Watch::default()).unwrap();
    let g = look(&thing((100.0, 90.0), 667, 1000));
    assert!(g.seen() && g.lit().unwrap().starts_with("data:image/png;base64,"));
    assert_eq!((g.size, g.rgb.len()), ((W as u32, H as u32), W * H * 3));
    let at = |x: usize, y: usize| g.shape[y * W + x];
    assert_eq!((at(100, 90), at(150, 90), at(100, 20)), (255, 0, 0));
}

// A page with a card at 100, 50 that is 120 wide and 70 high.
fn card(_: usize) -> Vec<u8> {
    let one = |i: usize| {
        let card = (100..220).contains(&(i % W)) && (50..120).contains(&(i / W));
        if card {
            [30, 34, 60]
        } else {
            [244, 244, 240]
        }
    };
    (0..W * H).flat_map(one).collect()
}

#[test]
fn without_the_models_a_click_still_finds_a_card() {
    let Some(mut p) = Place::new("glimpse-card").drawn(30, card) else {
        return;
    };
    p.0.pack = &crate::objects::packs::FINDING;
    let look =
        |at: (f32, f32)| job::glimpse(&p.0, &p.1, &thing(at, 300, 1000), true, &Watch::default());
    let o = look((150.0, 80.0)).unwrap().object;
    let [x, y, w, h] = o.rect.unwrap();
    let px = [x * 320.0, y * 180.0, w * 320.0, h * 180.0].map(|v| v.round());
    assert_eq!(
        (o.kind, px, o.round),
        (Kind::Box, [100.0, 50.0, 120.0, 70.0], 0.0)
    );
    assert!(o.points.is_empty() && o.told());
}

// Six cards of 80 by 60, and a red spot on the first one.
fn page(_: usize) -> Vec<u8> {
    let one = |i: usize| {
        let (x, y) = (i % W, i / W);
        let on = (20..300).contains(&x)
            && (x - 20) % 100 < 80
            && (20..160).contains(&y)
            && (y - 20) % 80 < 60;
        match (on, (40..60).contains(&x) && (40..60).contains(&y)) {
            (true, true) => [220, 40, 40],
            (true, false) => [30, 34, 60],
            _ => [244, 244, 240],
        }
    };
    (0..W * H).flat_map(one).collect()
}

#[test]
fn one_click_on_a_page_is_the_card_and_two_are_a_thing_on_it() {
    let Some(p) = Place::new("glimpse-page").drawn(30, page) else {
        return;
    };
    let look = |o: &Object| job::glimpse(&p.0, &p.1, o, true, &Watch::default()).unwrap();
    let one = thing((85.0, 30.0), 300, 1000);
    let o = look(&one).object;
    let px = o
        .rect
        .map(|[x, y, w, h]| [x * 320.0, y * 180.0, w * 320.0, h * 180.0].map(|v| v.round()));
    assert_eq!((o.kind, px), (Kind::Box, Some([20.0, 20.0, 80.0, 60.0])));
    let on = |x: f32, y: f32| [x / 320.0, y / 180.0, 1.0];
    let two = Object {
        points: vec![on(50.0, 50.0), on(55.0, 55.0)],
        ..one
    };
    let g = look(&two);
    let at = |x: usize, y: usize| g.shape[y * W + x];
    assert_eq!(
        (g.object.kind, at(50, 50), at(80, 50)),
        (Kind::Thing, 255, 0)
    );
}

#[test]
fn a_box_has_the_corners_it_was_given() {
    let shape = boxed([0.25, 0.25, 0.5, 0.5], 60.0, (320, 180));
    let at = |x: usize, y: usize| shape[y * 320 + x];
    assert_eq!((at(160, 90), at(81, 90), at(78, 90)), (255, 255, 0));
    assert_eq!((at(81, 46), at(90, 55)), (0, 255), "ten points round");
}
