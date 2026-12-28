use super::*;
use crate::objects::fake::{thing, Place, H, R, W};
use crate::objects::film::{Seen, ShapeFilm};
use crate::objects::job;

fn found(p: &Place, o: &Object) -> ShapeFilm {
    job::find(&p.0, &p.1, o, &Watch::default()).unwrap();
    ShapeFilm::open(&crate::objects::file(&p.1, o)).unwrap()
}

// The middle of the shape and how many points it has, at a moment of the recording.
fn seen(f: &mut ShapeFilm, ms: u32) -> Option<(f32, f32, f32)> {
    let nth = f.nth(ms).unwrap();
    let Some(Seen::Sheet(px)) = f.picture(nth) else {
        return None;
    };
    let mut sum = (0.0, 0.0, 0.0);
    for (i, v) in px.iter().enumerate() {
        let a = *v as f32 / 255.0;
        let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
        sum = (sum.0 + x * a, sum.1 + y * a, sum.2 + a);
    }
    Some((sum.0 / sum.2, sum.1 / sum.2, sum.2))
}

#[test]
fn a_thing_is_followed_both_ways_from_where_it_was_clicked() {
    // It rests, goes to the right, and is gone in the end.
    let at = |i: usize| match i {
        0..=9 => Some((60.0, 90.0)),
        10..=49 => Some((60.0 + (i - 10) as f32 * 4.0, 90.0)),
        _ => None,
    };
    let Some(p) = Place::new("both-ways").with(60, at) else {
        return;
    };
    let mut f = found(&p, &thing((100.0, 90.0), 667, 2000));
    let area = std::f32::consts::PI * R * R;
    for i in [0, 5, 12, 20, 33, 49] {
        // The middle of the time this picture is on show.
        let ms = (i * 1000 / 30 + 10) as u32;
        let (x, y, a) = seen(&mut f, ms).unwrap_or_else(|| panic!("picture {i}"));
        let (wx, wy) = at(i).unwrap();
        assert!((x - wx).hypot(y - wy) < 0.6, "{i}: {x} {y}, not {wx} {wy}");
        assert!((a / area - 1.0).abs() < 0.04, "{i}: {a} of {area}");
    }
    assert_eq!(seen(&mut f, 1900), None);
    // The pictures in which it rests are one picture.
    assert!(f.many() < 46, "{}", f.many());
}

// A page with words that goes up by `down` points. The box is around a dark card on it.
fn page(down: usize) -> Vec<u8> {
    let word = |x: usize, y: usize| (x / 3 * 7 + y / 9 * 31) % 5 < 2 && y % 9 < 5;
    let one = |i: usize| {
        let (x, y) = (i % W, i / W + down);
        let card = (100..220).contains(&x) && (100..150).contains(&y);
        let (ink, paper) = if card { (230, 40) } else { (70, 250) };
        [if word(x, y) { ink } else { paper }; 3]
    };
    (0..W * H).flat_map(one).collect()
}

#[test]
fn a_box_goes_along_with_the_page_it_is_on() {
    let Some(p) = Place::new("box").drawn(40, |i| page(i.saturating_sub(9).min(20) * 3)) else {
        return;
    };
    let rect = [100.0 / 320.0, 100.0 / 180.0, 120.0 / 320.0, 50.0 / 180.0];
    let o = Object {
        kind: Kind::Box,
        rect: Some(rect),
        points: Vec::new(),
        ..thing((0.0, 0.0), 0, 1333)
    };
    let mut f = found(&p, &o);
    let mut there = |ms: u32| {
        let nth = f.nth(ms).unwrap();
        f.picture(nth)
    };
    assert_eq!(there(10), Some(Seen::Box(rect)));
    let Some(Seen::Box([x, y, w, h])) = there(1300) else {
        panic!("it is still there");
    };
    assert_eq!((x, w, h), (rect[0], rect[2], rect[3]));
    assert!((y - 40.0 / 180.0).abs() < 1e-4, "{y}");
}

#[test]
fn one_that_is_there_only_for_a_while_is_looked_for_only_then() {
    let Some(p) = Place::new("while").with(60, |i| Some((60.0 + i as f32, 90.0))) else {
        return;
    };
    let mut o = thing((90.0, 90.0), 1000, 1500);
    o.start_ms = 800;
    let f = found(&p, &o);
    assert_eq!((f.head.from_ms, f.head.to_ms), (800, 1500));
    assert!((18..=23).contains(&f.many()), "{}", f.many());
}
