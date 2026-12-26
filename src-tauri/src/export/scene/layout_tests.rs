use super::*;
use crate::actions::model::{ActionEvent, ActionKind, LayoutId};
use crate::edit::model::LayoutSeg;
use crate::export::scene::{resolve, Scene};
use crate::settings::appearance::{layout_for, overlay_for, AppearanceSettings};

fn scene_of(app: &AppearanceSettings, id: LayoutId) -> Scene {
    let ma = app.for_id(id);
    resolve(
        id,
        &layout_for(ma, 3840, 2160),
        &overlay_for(ma, 3840, 2160, true),
        1920,
        1080,
    )
}

fn seg(id: &str, start: u32, end: u32, layout: &str, transition_ms: u32) -> LayoutSeg {
    LayoutSeg {
        id: id.into(),
        start_ms: start,
        end_ms: end,
        layout: layout.into(),
        transition_ms,
        easing: "smooth".into(),
        transition_out_ms: 0,
        easing_out: "smooth".into(),
        arrangement: None,
    }
}
fn with_exit(s: LayoutSeg, transition_out_ms: u32) -> LayoutSeg {
    LayoutSeg {
        transition_out_ms,
        ..s
    }
}

fn rect_delta(a: &Scene, b: &Scene) -> f32 {
    let (p, q) = (a.screen.rect, b.screen.rect);
    [
        (p.x - q.x).abs(),
        (p.y - q.y).abs(),
        (p.w - q.w).abs(),
        (p.h - q.h).abs(),
    ]
    .into_iter()
    .fold(0.0f32, f32::max)
}

#[test]
fn no_actions_is_screenfocus_everywhere() {
    let app = AppearanceSettings::default();
    let track = LayoutTrack::new(&[], &app, 3840, 2160, 1920, 1080, 350);
    let screen = scene_of(&app, LayoutId::Screen);
    assert_eq!(track.scene_at(0), screen);
    assert_eq!(track.scene_at(100_000), screen);
}

#[test]
fn switch_transitions_then_settles() {
    let app = AppearanceSettings::default();
    let acts = vec![ActionEvent {
        t: 1000,
        kind: ActionKind::SetLayout(LayoutId::Camera),
    }];
    let track = LayoutTrack::new(&acts, &app, 3840, 2160, 1920, 1080, 400);
    let screen = scene_of(&app, LayoutId::Screen);
    let camera = scene_of(&app, LayoutId::Camera);
    assert_eq!(track.scene_at(999), screen);
    assert_eq!(track.scene_at(1000), screen);
    assert_eq!(track.scene_at(1400), camera);
    let mid = track.scene_at(1200);
    let (lo, hi) = (
        camera.screen.rect.w.min(screen.screen.rect.w),
        camera.screen.rect.w.max(screen.screen.rect.w),
    );
    assert!(mid.screen.rect.w > lo && mid.screen.rect.w < hi);
}

#[test]
fn latest_switch_wins() {
    let app = AppearanceSettings::default();
    let acts = vec![
        ActionEvent {
            t: 100,
            kind: ActionKind::SetLayout(LayoutId::Camera),
        },
        ActionEvent {
            t: 200,
            kind: ActionKind::SetLayout(LayoutId::Presenter),
        },
    ];
    let track = LayoutTrack::new(&acts, &app, 3840, 2160, 1920, 1080, 0);
    assert_eq!(track.scene_at(10_000), scene_of(&app, LayoutId::Presenter));
}

#[test]
fn per_segment_transition_feel_drives_the_crossfade() {
    let app = AppearanceSettings::default();
    let segs = vec![
        seg("l0", 0, 1000, "screen", 0),
        seg("l1", 1000, 4000, "camera", 400),
    ];
    let track = LayoutTrack::from_segs(&segs, &app, 3840, 2160, 1920, 1080);
    assert_ne!(
        track.scene_at(1200),
        scene_of(&app, LayoutId::Camera),
        "at 200/400ms the fade should not have reached camera yet"
    );
    let snap = vec![
        seg("l0", 0, 1000, "screen", 0),
        seg("l1", 1000, 4000, "camera", 0),
    ];
    assert_eq!(
        LayoutTrack::from_segs(&snap, &app, 3840, 2160, 1920, 1080).scene_at(1000),
        scene_of(&app, LayoutId::Camera)
    );
}

#[test]
fn a_gap_between_segments_falls_back_to_screen() {
    let app = AppearanceSettings::default();
    let screen = scene_of(&app, LayoutId::Screen);
    let segs = vec![
        seg("l0", 0, 1000, "camera", 0),
        seg("l1", 2000, 3000, "presenter", 0),
    ];
    let track = LayoutTrack::from_segs(&segs, &app, 3840, 2160, 1920, 1080);
    assert_eq!(track.scene_at(500), scene_of(&app, LayoutId::Camera));
    assert_eq!(track.scene_at(1500), screen);
    assert_eq!(track.scene_at(3500), screen);
    assert_eq!(track.scene_at(2500), scene_of(&app, LayoutId::Presenter));
}

#[test]
fn default_zero_exit_is_the_historical_hard_cut() {
    let app = AppearanceSettings::default();
    let segs = vec![
        seg("l0", 0, 1000, "camera", 0),
        seg("l1", 2000, 3000, "presenter", 0),
    ];
    let track = LayoutTrack::from_segs(&segs, &app, 3840, 2160, 1920, 1080);
    assert_eq!(
        track.scene_at(999),
        scene_of(&app, LayoutId::Camera),
        "last active ms is still fully camera"
    );
    assert_eq!(
        track.scene_at(1000),
        scene_of(&app, LayoutId::Screen),
        "and it cuts to the gap default"
    );
}

#[test]
fn exit_blend_completes_exactly_at_end_ms() {
    let app = AppearanceSettings::default();
    let (camera, screen) = (
        scene_of(&app, LayoutId::Camera),
        scene_of(&app, LayoutId::Screen),
    );
    let segs = vec![with_exit(seg("l0", 0, 1000, "camera", 0), 400)];
    let track = LayoutTrack::from_segs(&segs, &app, 3840, 2160, 1920, 1080);
    assert_eq!(
        track.scene_at(599),
        camera,
        "before the exit window nothing has moved"
    );
    assert_eq!(
        track.scene_at(600),
        camera,
        "the window opens AT f=0, i.e. still fully camera"
    );
    let mid = track.scene_at(800);
    assert!(
        rect_delta(&mid, &camera) > 1.0 && rect_delta(&mid, &screen) > 1.0,
        "mid-exit is between the two"
    );
    assert!(
        rect_delta(&track.scene_at(999), &track.scene_at(1000)) < 0.05,
        "the exit must land on the successor's pose, not jump to it"
    );
    assert_eq!(track.scene_at(1000), screen);
    assert_eq!(ease(Easing::Smooth, (1000u32 - 600) as f32 / 400.0), 1.0);
    assert_eq!(Scene::lerp(&camera, &screen, 1.0), screen);
}

#[test]
fn a_gapless_successors_entry_wins_the_overlap() {
    let app = AppearanceSettings::default();
    let camera = scene_of(&app, LayoutId::Camera);
    let segs = vec![
        with_exit(seg("l0", 0, 1000, "camera", 0), 400),
        seg("l1", 1000, 2000, "presenter", 400),
    ];
    let track = LayoutTrack::from_segs(&segs, &app, 3840, 2160, 1920, 1080);
    for t in [600, 800, 999] {
        assert_eq!(track.scene_at(t), camera, "exit suppressed at {t}");
    }
    assert_eq!(
        track.scene_at(1000),
        camera,
        "the successor's entry starts FROM camera - seamless"
    );
    assert_eq!(track.scene_at(1400), scene_of(&app, LayoutId::Presenter));
    let hard = vec![
        with_exit(seg("l0", 0, 1000, "camera", 0), 400),
        seg("l1", 1000, 2000, "presenter", 0),
    ];
    let track = LayoutTrack::from_segs(&hard, &app, 3840, 2160, 1920, 1080);
    assert_ne!(
        track.scene_at(800),
        camera,
        "exit runs into a hard-cutting successor"
    );
    assert!(rect_delta(&track.scene_at(999), &scene_of(&app, LayoutId::Presenter)) < 0.05);
}

#[path = "layout_arrangement_tests.rs"]
mod arrangement_tests;

#[test]
fn anchor_frame_follows_the_panel_frame_by_frame() {
    use crate::export::scene::Panel;
    use crate::export::types::{FramePoint, RectF};
    let panel = |x: f32, y: f32, w: f32, h: f32| Panel {
        rect: RectF { x, y, w, h },
        radius: 0.0,
        alpha: 1.0,
        ring_px: 0.0,
        ring_color: [0, 0, 0],
    };
    let scene = |r: RectF| Scene {
        screen: panel(r.x, r.y, r.w, r.h),
        camera: panel(0.0, 0.0, 1.0, 1.0),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
        },
    };
    let raw = vec![ZoomRegion {
        start_ms: 0,
        end_ms: 5000,
        zoom_in_ms: 350,
        zoom_out_ms: 450,
        target_scale: 2.0,
        anchor: FramePoint { x: 960.0, y: 540.0 },
        easing: Easing::Smooth,
        easing_out: Easing::Smooth,
        layer: 0,
        cam_action: None,
        follow_cursor: false,
    }];
    let mut out = Vec::new();
    anchor_frame(
        &raw,
        &scene(RectF {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
        }),
        &mut out,
    );
    assert_eq!(
        out[0].anchor,
        FramePoint { x: 960.0, y: 540.0 },
        "a full-frame panel is the identity"
    );
    anchor_frame(
        &raw,
        &scene(RectF {
            x: 100.0,
            y: 50.0,
            w: 960.0,
            h: 540.0,
        }),
        &mut out,
    );
    assert_eq!(out.len(), 1, "the buffer is refilled, not appended to");
    assert_eq!(
        out[0].anchor,
        FramePoint { x: 580.0, y: 320.0 },
        "the same aim, at the centre of the half-size panel"
    );
    assert_eq!(
        raw[0].anchor,
        FramePoint { x: 960.0, y: 540.0 },
        "the raw anchor is never touched"
    );
}

#[test]
fn a_shorter_layout_shows_on_top_of_a_longer_one_and_the_long_one_carries_on() {
    let app = AppearanceSettings::default();
    let long = seg("l0", 0, 10_000, "camera", 0);
    for start in [0, 4000] {
        let short = seg("l1", start, start + 2000, "presenter", 0);
        for segs in [[long.clone(), short.clone()], [short.clone(), long.clone()]] {
            let track = LayoutTrack::from_segs(&segs, &app, 3840, 2160, 1920, 1080);
            assert_eq!(
                track.scene_at(start + 1000),
                scene_of(&app, LayoutId::Presenter)
            );
            assert_eq!(
                track.scene_at(start + 2500),
                scene_of(&app, LayoutId::Camera)
            );
        }
    }
}
