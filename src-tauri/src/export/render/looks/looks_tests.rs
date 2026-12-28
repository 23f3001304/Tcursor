use super::*;
use crate::export::looks::catalog::{catalog, Place};
use crate::export::looks::plan::given::Given;

fn cut(start_ms: u32, end_ms: u32) -> Look {
    let cuts = catalog().looks.iter().find(|e| e.place == Place::Cut);
    Given::look(&cuts.unwrap().key, start_ms, end_ms)
}

const VIEW: (Camera, FramePoint) = (
    Camera {
        cx: 1.0,
        cy: 2.0,
        scale: 3.0,
    },
    FramePoint { x: 4.0, y: 5.0 },
);

#[test]
fn a_change_over_keeps_the_frame_it_left_until_it_is_over() {
    let s = LookState::new(vec![cut(1000, 1800), cut(3000, 3500)]);
    assert!(s.leaves(990, None, None).is_none());
    let first = s.leaves(1000, None, None).unwrap();
    assert_eq!(first.start_ms, 1000);
    let later = s.leaves(1500, None, Some(first)).unwrap();
    assert_eq!(later.start_ms, 1000);
    assert!(s.leaves(1800, None, Some(later.clone())).is_none());
    assert_eq!(s.leaves(3000, None, Some(later)).unwrap().start_ms, 3000);
}

// What is hidden goes by the time of the picture, so the pose itself has to be from there.
#[test]
fn a_change_over_that_is_tried_on_leaves_another_moment() {
    let scene = crate::export::scene::Scene {
        screen: crate::export::gpu::stage::nowhere(),
        camera: crate::export::gpu::stage::nowhere(),
        src: crate::export::coordmap::full_src(16, 9),
    };
    let at = FramePoint { x: 0.0, y: 0.0 };
    let last = FramePose {
        ev_t: 0,
        out_t: 990,
        film_t: 990,
        scene,
        cur: at,
        cam: VIEW.0,
        mix: None,
        hold: None,
        clip_mix: None,
        tilt_deg: 0.0,
        trail: Default::default(),
        follow: at,
        was: None,
        dt_ms: 16.0,
        cut: None,
        empty: false,
        leaves: None,
    };
    let from = |s: &LookState| {
        let left = s.leaves(1000, Some(&last), None).unwrap();
        left.pose.unwrap().out_t
    };
    assert_eq!(from(&LookState::new(vec![cut(1000, 1800)])), 990);
    let mut s = LookState::default();
    s.try_on(cut(1000, 1800), None, 1600);
    assert_eq!(from(&s), 190);
}

#[test]
fn the_slow_follower_starts_on_the_pointer_and_closes_in_on_it() {
    let mut s = LookState::default();
    assert_eq!(s.step([0.2, 0.4], VIEW, 16.0), [0.2, 0.4]);
    let one = s.step([0.8, 0.4], VIEW, 16.0);
    assert!(one[0] > 0.2 && one[0] < 0.3);
    let two = (0..200).fold(one, |_, _| s.step([0.8, 0.4], VIEW, 16.0));
    assert!((two[0] - 0.8).abs() < 1e-3);
}

#[test]
fn the_follower_takes_the_same_way_at_any_frame_rate() {
    let after = |dt: f32, steps: usize| {
        let mut s = LookState::default();
        s.step([0.0, 0.0], VIEW, dt);
        (0..steps).fold([0.0; 2], |_, _| s.step([1.0, 1.0], VIEW, dt))[0]
    };
    assert!((after(10.0, 30) - after(30.0, 10)).abs() < 1e-3);
}

#[test]
fn after_a_jump_nothing_glides_and_nothing_smears() {
    let mut s = LookState::default();
    s.step([0.1, 0.1], VIEW, 16.0);
    assert!(s.was().is_some());
    s.jump();
    assert!(s.was().is_none());
    assert_eq!(s.step([0.9, 0.9], VIEW, 16.0), [0.9, 0.9]);
}
