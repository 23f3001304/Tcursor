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

#[test]
fn a_box_has_the_corners_it_was_given() {
    let shape = boxed([0.25, 0.25, 0.5, 0.5], 60.0, (320, 180));
    let at = |x: usize, y: usize| shape[y * 320 + x];
    assert_eq!((at(160, 90), at(81, 90), at(78, 90)), (255, 255, 0));
    assert_eq!((at(81, 46), at(90, 55)), (0, 255), "ten points round");
}
