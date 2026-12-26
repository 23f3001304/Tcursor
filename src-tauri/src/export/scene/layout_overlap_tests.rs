use super::*;
use crate::actions::model::LayoutId;
use crate::edit::model::LayoutSeg;
use crate::export::scene::{resolve, Scene};
use crate::settings::appearance::{layout_for, overlay_for, AppearanceSettings};

const LAYOUTS: [&str; 4] = ["screen", "camera", "presenter", "camera_only"];

fn seg(start: u32, end: u32, layout: &str) -> LayoutSeg {
    LayoutSeg {
        id: format!("{layout}{start}"),
        start_ms: start,
        end_ms: end,
        layout: layout.into(),
        transition_ms: 600,
        easing: "smooth".into(),
        transition_out_ms: 600,
        easing_out: "smooth".into(),
        arrangement: None,
    }
}

fn track(segs: &[LayoutSeg]) -> LayoutTrack {
    LayoutTrack::from_segs(segs, &AppearanceSettings::default(), 1920, 1080, 1920, 1080)
}

fn delta(a: &Scene, b: &Scene) -> f32 {
    let one = |p: &crate::export::scene::Panel, q: &crate::export::scene::Panel| {
        [
            p.rect.x - q.rect.x,
            p.rect.y - q.rect.y,
            p.rect.w - q.rect.w,
            p.rect.h - q.rect.h,
            (p.alpha - q.alpha) * 1000.0,
        ]
        .into_iter()
        .fold(0.0f32, |m, d| m.max(d.abs()))
    };
    one(&a.screen, &b.screen).max(one(&a.camera, &b.camera))
}

fn worst_step(t: &LayoutTrack, to: u32) -> (f32, u32) {
    (1..to)
        .map(|ms| (delta(&t.scene_at(ms - 1), &t.scene_at(ms)), ms))
        .fold((0.0, 0), |m, d| if d.0 > m.0 { d } else { m })
}

const SMOOTH: f32 = 40.0;

#[test]
fn a_short_layout_never_jumps_into_or_out_of_the_long_one_under_it() {
    let long = || seg(1000, 6000, "camera");
    let cases: [(&str, Vec<LayoutSeg>); 9] = [
        ("in the middle", vec![long(), seg(3000, 4500, "presenter")]),
        (
            "during the long one's entry",
            vec![long(), seg(1200, 1500, "presenter")],
        ),
        (
            "starting inside the entry",
            vec![long(), seg(1300, 4000, "presenter")],
        ),
        (
            "starting with it",
            vec![long(), seg(1000, 1400, "presenter")],
        ),
        (
            "during its exit",
            vec![long(), seg(5500, 5800, "presenter")],
        ),
        (
            "ending inside the exit",
            vec![long(), seg(4000, 5700, "presenter")],
        ),
        ("ending with it", vec![long(), seg(5600, 6000, "presenter")]),
        (
            "back to back",
            vec![
                long(),
                seg(2000, 3000, "presenter"),
                seg(3000, 4000, "camera_only"),
            ],
        ),
        ("outliving it", vec![long(), seg(5700, 7000, "presenter")]),
    ];
    for (name, segs) in cases {
        let (d, at) = worst_step(&track(&segs), 8000);
        assert!(d < SMOOTH, "{name}: the scene jumps {d:.0} at {at} ms");
    }
}

#[test]
fn a_layout_that_was_never_seen_starting_does_not_bring_the_old_one_back() {
    let app = AppearanceSettings::default();
    let ma = app.for_id(LayoutId::Camera);
    let camera = resolve(
        LayoutId::Camera,
        &layout_for(ma, 1920, 1080),
        &overlay_for(ma, 1920, 1080, true),
        1920,
        1080,
    );
    let t = track(&[seg(1000, 6000, "camera"), seg(1000, 1400, "presenter")]);
    assert_eq!(t.scene_at(1400), camera);
}

#[test]
fn any_pile_of_layouts_moves_without_a_jump_and_always_ends() {
    let mut x = 0x2545_f491u32;
    let mut next = |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    for round in 0..300 {
        let segs: Vec<LayoutSeg> = (0..4)
            .map(|_| {
                let start = next(30) * 100;
                let len = 300 + next(20) * 100;
                seg(start, start + len, LAYOUTS[next(4) as usize])
            })
            .collect();
        let (d, at) = worst_step(&track(&segs), 5400);
        assert!(
            d < SMOOTH,
            "round {round}: jumps {d:.0} at {at} ms in {:?}",
            segs.iter()
                .map(|s| (s.start_ms, s.end_ms, &s.layout))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn chains_of_hard_cuts_and_long_exits_never_recurse_for_ever() {
    let feel = |mut s: LayoutSeg, tin, tout| {
        (s.transition_ms, s.transition_out_ms) = (tin, tout);
        s
    };
    let t = track(&[
        feel(seg(0, 1000, "camera"), 0, 600),
        feel(seg(700, 3000, "presenter"), 2000, 0),
        feel(seg(1000, 1500, "camera_only"), 0, 500),
    ]);
    for ms in 0..3200 {
        t.scene_at(ms);
    }
}
