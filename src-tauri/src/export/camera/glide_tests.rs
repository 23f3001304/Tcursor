use super::*;
use crate::export::camera::CameraSim;
use crate::export::types::{Easing, FramePoint, ZoomConfig, ZoomRegion};

const W: f32 = 1920.0;
const H: f32 = 1080.0;
const FULL: Camera = Camera {
    cx: W / 2.0,
    cy: H / 2.0,
    scale: 1.0,
};

fn cam(cx: f32, cy: f32, scale: f32) -> Camera {
    Camera { cx, cy, scale }
}

// How far a point of the page is from the middle of the picture.
fn off(c: Camera, x: f32, y: f32) -> f32 {
    ((x - c.cx) * c.scale).hypot((y - c.cy) * c.scale)
}

fn steps(from: Camera, to: Camera) -> Vec<Camera> {
    (0..=60)
        .map(|i| glide(from, to, i as f32 / 60.0, W))
        .collect()
}

#[test]
fn what_it_moves_to_never_drifts_away() {
    for scale in [1.4, 2.0, 3.0, 5.0] {
        for (x, y) in [(400.0, 300.0), (1500.0, 800.0), (960.0, 700.0)] {
            let to = cam(
                f32::clamp(x, W / 2.0 / scale, W - W / 2.0 / scale),
                f32::clamp(y, H / 2.0 / scale, H - H / 2.0 / scale),
                scale,
            );
            let way = steps(FULL, to);
            for p in way.windows(2) {
                assert!(p[1].scale >= p[0].scale - 1e-3, "it keeps growing");
                assert!(
                    off(p[1], to.cx, to.cy) <= off(p[0], to.cx, to.cy) + 0.5,
                    "{scale}: {p:?}"
                );
            }
        }
    }
}

#[test]
fn it_starts_and_ends_exactly_and_is_the_same_way_back() {
    let to = cam(500.0, 400.0, 2.4);
    let way = steps(FULL, to);
    let back = steps(to, FULL);
    assert_eq!((way[0].cx, way[0].scale), (FULL.cx, 1.0));
    assert_eq!((way[60].cx, way[60].scale), (500.0, 2.4));
    for (a, b) in way.iter().zip(back.iter().rev()) {
        assert!((a.cx - b.cx).abs() < 0.5 && (a.scale - b.scale).abs() < 1e-3);
    }
}

#[test]
fn a_long_way_steps_back_a_little_and_a_short_one_hardly() {
    let least = |to: Camera| {
        let way = steps(cam(500.0, 400.0, 2.0), to);
        way.iter().map(|c| c.scale).fold(f32::MAX, f32::min)
    };
    let far = least(cam(1400.0, 700.0, 2.0));
    assert!((1.3..1.9).contains(&far), "{far}");
    let near = least(cam(620.0, 420.0, 2.0));
    assert!(near > 1.97, "{near}");
}

fn zoom(start_ms: u32, end_ms: u32, x: f32, y: f32) -> ZoomRegion {
    ZoomRegion {
        start_ms,
        end_ms,
        zoom_in_ms: 500,
        zoom_out_ms: 500,
        target_scale: 2.0,
        anchor: FramePoint { x, y },
        easing: Easing::Smooth,
        easing_out: Easing::Smooth,
        layer: 0,
        cam_action: None,
        follow_cursor: false,
    }
}

fn least_scale(all: &[ZoomRegion], from: u32, to: u32) -> f32 {
    let mut s = CameraSim::new(1920, 1080);
    let (cfg, at) = (ZoomConfig::default(), FramePoint { x: 960.0, y: 540.0 });
    let mut least = f32::MAX;
    for i in 0.. {
        let t = (i as f32 * 1000.0 / 60.0) as u32;
        if t > to {
            return least;
        }
        let c = s.step(t, 1000.0 / 60.0, at, all, &cfg);
        if t >= from {
            least = least.min(c.scale);
        }
    }
    least
}

#[test]
fn zooms_that_touch_hand_over_without_going_out() {
    let (a, b) = (zoom(0, 2000, 700.0, 400.0), zoom(2000, 4000, 900.0, 500.0));
    assert!(least_scale(&[a, b], 600, 3400) > 1.9);
    let late = zoom(2060, 4000, 900.0, 500.0);
    assert!(least_scale(&[a, late], 600, 3400) > 1.9, "a hair of a gap");
    let apart = zoom(3000, 5000, 900.0, 500.0);
    assert!(least_scale(&[a, apart], 600, 3400) < 1.01, "a real pause");
}

#[test]
fn on_the_way_out_the_middle_moves_evenly_too() {
    let mut s = CameraSim::new(1920, 1080);
    let (cfg, at) = (ZoomConfig::default(), FramePoint { x: 960.0, y: 540.0 });
    let r = [zoom(0, 3000, 480.0, 270.0)];
    let mut way = Vec::new();
    for i in 0..=180 {
        let t = (i as f32 * 1000.0 / 60.0) as u32;
        let c = s.step(t, 1000.0 / 60.0, at, &r, &cfg);
        if t >= 2500 {
            way.push(off(c, 480.0, 270.0));
        }
    }
    let half = way[way.len() / 2];
    assert!(way.windows(2).all(|p| p[1] >= p[0] - 0.5), "{way:?}");
    assert!(half > 100.0, "it leaves the corner at once: {half}");
}
