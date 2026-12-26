use super::*;
use crate::events::model::{Button, EventKind, MouseEvent, ScreenInfo};
use crate::export::types::ZoomConfig;
fn down(t: u32, x: i32, y: i32) -> MouseEvent {
    MouseEvent {
        t,
        kind: EventKind::Down,
        x,
        y,
        button: Some(Button::Left),
    }
}

#[test]
fn two_far_apart_clicks_make_two_regions() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let cfg = ZoomConfig::default();
    let ev = vec![down(1000, 100, 100), down(5000, 1500, 900)];
    let r = generate(&ev, &s, &cfg, &[], false);
    assert_eq!(r.len(), 2);
    assert_eq!(
        r[0].anchor,
        crate::export::types::FramePoint { x: 100.0, y: 100.0 }
    );
    assert_eq!(r[0].start_ms, 1000);
    assert_eq!(r[0].end_ms, 1000 + cfg.idle_release_ms + cfg.zoom_out_ms);
}

#[test]
fn nearby_rapid_clicks_merge_into_one_region() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let cfg = ZoomConfig::default();
    let ev = vec![
        down(1000, 500, 500),
        down(1300, 520, 510),
        down(1600, 540, 505),
    ];
    let r = generate(&ev, &s, &cfg, &[], false);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].start_ms, 1000);
    assert_eq!(r[0].end_ms, 1600 + cfg.idle_release_ms + cfg.zoom_out_ms);
}

#[test]
fn click_while_zoomed_extends_regardless_of_distance() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let cfg = ZoomConfig::default();
    let ev = vec![down(1000, 100, 100), down(1500, 1800, 1000)];
    let r = generate(&ev, &s, &cfg, &[], false);
    assert_eq!(
        r.len(),
        1,
        "far-but-soon click should extend the active zoom"
    );
    assert_eq!(
        r[0].anchor,
        crate::export::types::FramePoint { x: 100.0, y: 100.0 }
    );
    assert_eq!(r[0].end_ms, 1500 + cfg.idle_release_ms + cfg.zoom_out_ms);
}

#[test]
fn idle_clicks_release_between_clusters() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let cfg = ZoomConfig::default();
    let ev = vec![down(1000, 100, 100), down(9000, 1500, 900)];
    let r = generate(&ev, &s, &cfg, &[], false);
    assert_eq!(r.len(), 2);
    assert!(r[0].end_ms < r[1].start_ms);
}

#[test]
fn clicks_to_trigger_two_needs_a_quick_double_click() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let mut cfg = ZoomConfig::default();
    cfg.clicks_to_trigger = 2;
    assert!(generate(&[down(1000, 100, 100)], &s, &cfg, &[], false).is_empty());
    let ev = vec![down(1000, 100, 100), down(1300, 110, 105)];
    let r = generate(&ev, &s, &cfg, &[], false);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].start_ms, 1000);
    assert_eq!(
        r[0].anchor,
        crate::export::types::FramePoint { x: 100.0, y: 100.0 }
    );
}

#[test]
fn clicks_to_trigger_two_ignores_slow_clicks() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let mut cfg = ZoomConfig::default();
    cfg.clicks_to_trigger = 2;
    let ev = vec![down(1000, 100, 100), down(3000, 100, 100)];
    assert!(generate(&ev, &s, &cfg, &[], false).is_empty());
}

#[test]
fn typing_extends_the_hold_when_smart() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let cfg = ZoomConfig::default();
    let ev = vec![down(1000, 100, 100)];
    let typing = vec![1500u32, 3000, 4500];
    let r = generate(&ev, &s, &cfg, &typing, true);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].end_ms, 4500 + cfg.idle_release_ms + cfg.zoom_out_ms);
}

#[test]
fn typing_ignored_when_not_smart() {
    let s = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let cfg = ZoomConfig::default();
    let ev = vec![down(1000, 100, 100)];
    let r = generate(&ev, &s, &cfg, &[1500, 3000, 4500], false);
    assert_eq!(r[0].end_ms, 1000 + cfg.idle_release_ms + cfg.zoom_out_ms);
}

const FULL_HD: ScreenInfo = ScreenInfo {
    w: 1920,
    h: 1080,
    origin_x: 0,
    origin_y: 0,
};

fn spans(clicks: &[u32]) -> Vec<(u32, u32)> {
    let ev: Vec<MouseEvent> = clicks.iter().map(|&t| down(t, 100, 100)).collect();
    generate(&ev, &FULL_HD, &ZoomConfig::default(), &[], false)
        .iter()
        .map(|r| (r.start_ms, r.end_ms))
        .collect()
}

#[test]
fn a_click_while_the_camera_is_still_leaving_carries_the_zoom_on() {
    let cfg = ZoomConfig::default();
    let tail = cfg.idle_release_ms + cfg.zoom_out_ms;
    let second = 1000 + cfg.idle_release_ms + cfg.zoom_out_ms / 2;
    assert!(second < 1000 + tail, "it lands on the way out");
    assert_eq!(spans(&[1000, second]), vec![(1000, second + tail)]);
}

#[test]
fn a_zoom_that_would_dip_out_and_straight_back_in_is_one_zoom() {
    let cfg = ZoomConfig::default();
    let tail = cfg.idle_release_ms + cfg.zoom_out_ms;
    let ramps = cfg.zoom_in_ms + cfg.zoom_out_ms;
    let near = 1000 + tail + ramps - 1;
    assert_eq!(spans(&[1000, near]), vec![(1000, near + tail)]);
    let far = 1000 + tail + ramps;
    assert_eq!(
        spans(&[1000, far]),
        vec![(1000, 1000 + tail), (far, far + tail)]
    );
}

#[test]
fn zooms_never_overlap_however_the_clicks_fall() {
    let mut seed = 7u32;
    let mut t = 0u32;
    let clicks: Vec<u32> = (0..400)
        .map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            t += (seed >> 16) % 5000;
            t
        })
        .collect();
    let got = spans(&clicks);
    assert!(got.len() > 20, "{}", got.len());
    assert!(got.windows(2).all(|w| w[0].1 < w[1].0), "{got:?}");
    let last = *clicks.last().unwrap();
    assert!(got.iter().any(|&(a, b)| (a..=b).contains(&last)));
}
