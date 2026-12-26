use crate::export::gpu::frame::cover_rect;
use crate::export::gpu::stage::*;

const RED: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [255, 0, 0, 255];

fn near(p: [u8; 4], want: [u8; 4], by: i32) -> bool {
    p.iter()
        .zip(want)
        .all(|(a, b)| (*a as i32 - b as i32).abs() <= by)
}

#[test]
fn the_screen_sits_on_the_background() {
    let mut s = Stage::new(8, 8, BLUE, (solid(4, 4, RED), 4, 4));
    s.scene.screen = panel(2.0, 2.0, 4.0, 4.0, 1.0);
    for (name, out) in s.shots() {
        assert_eq!(out.len(), 8 * 8 * 4, "{name}");
        assert_eq!(at(&out, 8, 0, 0), BLUE, "{name}: the corner is background");
        let p = at(&out, 8, 3, 3);
        assert!(near(p, RED, 4), "{name}: inside is the screen, got {p:?}");
    }
}

#[test]
fn a_still_full_frame_is_the_recording_itself() {
    let mut s = Stage::new(16, 16, BLUE, (bands(16, 16, &[RED, GREEN]), 16, 16));
    s.scene.screen = panel(0.0, 0.0, 16.0, 16.0, 1.0);
    for (name, out) in s.shots() {
        for (x, want) in [(2, RED), (13, GREEN)] {
            let p = at(&out, 16, x, 8);
            assert!(near(p, want, 4), "{name}: {p:?} at {x}, want {want:?}");
        }
    }
}

#[test]
fn a_covering_crop_trims_the_mismatched_axis_only() {
    let r = |src, panel| {
        let c = cover_rect(src, panel);
        [c.x, c.y, c.w, c.h]
    };
    assert_eq!(r((1280, 720), (100.0, 100.0)), [280.0, 0.0, 720.0, 720.0]);
    assert_eq!(r((1280, 720), (448.0, 252.0)), [0.0, 0.0, 1280.0, 720.0]);
    assert_eq!(r((720, 720), (16.0, 9.0)), [0.0, 157.5, 720.0, 405.0]);
    assert_eq!(
        r((1080, 1920), (400.0, 400.0)),
        [0.0, 420.0, 1080.0, 1080.0]
    );
    assert!(r((0, 0), (0.0, 0.0)).iter().all(|v| v.is_finite()));
}

#[test]
fn a_wide_webcam_in_a_square_panel_shows_its_centre_not_a_squash() {
    let mut s = Stage::new(32, 24, [40, 40, 40, 255], (solid(16, 12, RED), 16, 12));
    s.webcam(&bands(48, 16, &[BLUE, GREEN, RED]), 48, 16);
    s.scene.camera = panel(8.0, 4.0, 16.0, 16.0, 1.0);
    for (name, out) in s.shots() {
        for x in [10, 15, 20] {
            let p = at(&out, 32, x, 12);
            assert!(near(p, GREEN, 12), "{name}: {p:?} at {x}");
        }
    }
}

#[test]
fn the_webcam_ring_is_a_band_inside_the_edge() {
    let mut s = Stage::new(24, 24, [50, 50, 50, 255], (solid(4, 4, RED), 4, 4));
    s.webcam(&solid(20, 20, GREEN), 20, 20);
    let mut cam = panel(2.0, 2.0, 20.0, 20.0, 1.0);
    cam.ring_px = 3.0;
    cam.ring_color = [255, 0, 0];
    s.scene.camera = cam;
    for (name, out) in s.shots() {
        let p = at(&out, 24, 2, 12);
        assert!(
            p[2] > 200 && p[1] < 60,
            "{name}: the ring colour, got {p:?}"
        );
        let p = at(&out, 24, 12, 12);
        assert!(near(p, GREEN, 4), "{name}: the middle is untouched: {p:?}");
        let p = at(&out, 24, 0, 12);
        assert_eq!(p, [50, 50, 50, 255], "{name}: nothing outside the panel");
    }
}

#[test]
fn a_zoomed_camera_leaves_the_webcam_where_it_is() {
    let mut s = Stage::new(32, 32, BLUE, (solid(32, 32, RED), 32, 32));
    s.webcam(&solid(8, 8, GREEN), 8, 8);
    s.scene.screen = panel(8.0, 8.0, 16.0, 16.0, 1.0);
    s.scene.camera = panel(20.0, 20.0, 8.0, 8.0, 1.0);
    s.cam.scale = 2.0;
    for (name, out) in s.shots() {
        let p = at(&out, 32, 2, 2);
        assert!(
            near(p, RED, 6),
            "{name}: twice as big fills the frame: {p:?}"
        );
        let p = at(&out, 32, 24, 24);
        assert!(near(p, GREEN, 6), "{name}: the webcam stays: {p:?}");
        let p = at(&out, 32, 17, 17);
        assert!(near(p, RED, 6), "{name}: and does not grow: {p:?}");
    }
}

#[test]
fn a_half_faded_panel_is_half_background() {
    let mut s = Stage::new(16, 16, [0, 0, 0, 255], (solid(16, 16, [200; 4]), 16, 16));
    s.scene.screen = panel(0.0, 0.0, 16.0, 16.0, 0.5);
    for (name, out) in s.shots() {
        let p = at(&out, 16, 8, 8);
        assert!((97..=103).contains(&p[0]), "{name}: {p:?}");
    }
}

#[test]
fn words_and_pointer_layers_are_laid_over_everything() {
    let mut s = Stage::new(16, 16, BLUE, (solid(16, 16, RED), 16, 16));
    s.scene.screen = panel(0.0, 0.0, 16.0, 16.0, 1.0);
    let dot = |px: [u8; 4], x: usize| {
        move |out: &mut [u8], w: u32, _: u32| {
            let i = (4 * w as usize + x) * 4;
            out[i..i + 4].copy_from_slice(&px);
            Some([x as u32, 4, x as u32 + 1, 5])
        }
    };
    s.layers[0].paint(dot([255, 255, 255, 255], 4));
    s.layers[1].paint(dot([0, 0, 0, 128], 8));
    for (name, out) in s.shots() {
        assert_eq!(at(&out, 16, 4, 4), [255; 4], "{name}: a solid word");
        let p = at(&out, 16, 8, 4);
        assert!((122..=132).contains(&p[2]), "{name}: half a shadow: {p:?}");
        assert!(near(at(&out, 16, 6, 4), RED, 4), "{name}: between them");
    }
}
