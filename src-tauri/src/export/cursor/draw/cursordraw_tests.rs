use super::*;

fn spr() -> CursorSprite {
    CursorSprite::new(vec![255u8; 4 * 4 * 4], 4, 4, (0.0, 0.0), 4)
}

fn checker() -> CursorSprite {
    let bgra = [0, 255, 255, 0].iter().flat_map(|&v| [v, v, v, 255]);
    CursorSprite::new(bgra.collect(), 2, 2, (0.0, 0.0), 2)
}

fn look(size_px: f32) -> Look {
    Look {
        size_px,
        blur: 0.0,
        bounce: 1.0,
        pose: BusyPose::still(),
        alpha: 1.0,
    }
}

fn drawn(spr: &CursorSprite, trail: &[(f32, f32)], look: Look) -> Vec<u8> {
    let mut px = vec![0u8; 40 * 40 * 4];
    let mut recent = Trail::default();
    for (i, at) in trail.iter().enumerate() {
        recent.reach(i as u32 * 16, *at);
    }
    let mut out = Canvas::new(40, 40);
    draw_cursor(&mut out, spr, &recent, &look, (0, 0, 40, 40));
    out.paint(&mut px);
    px
}

fn alpha(out: &[u8], x: usize, y: usize) -> u8 {
    out[(y * 40 + x) * 4 + 3]
}

#[test]
fn bounce_is_identity_when_disabled_or_idle() {
    assert_eq!(bounce_scale(&[], 1000, true, 0.5), 1.0);
    assert_eq!(bounce_scale(&[500], 1000, false, 0.5), 1.0);
    assert_eq!(bounce_scale(&[100], 5000, true, 0.5), 1.0);
}
#[test]
fn bounce_dips_right_after_a_click() {
    let s = bounce_scale(&[1000], 1010, true, 0.5);
    assert!(
        s < 1.0 && s > 0.5,
        "dips below 1.0 just after a click, got {s}"
    );
}
#[test]
fn higher_intensity_produces_deeper_dip() {
    let deep = bounce_scale(&[1000], 1000, true, 1.0);
    let shallow = bounce_scale(&[1000], 1000, true, 0.3);
    assert!(
        deep < shallow,
        "intensity 1.0 should dip deeper than 0.3, got {deep} vs {shallow}"
    );
}
#[test]
fn it_is_drawn_at_the_newest_point() {
    let out = drawn(&spr(), &[(20.0, 20.0)], look(8.0));
    assert_eq!(alpha(&out, 24, 24), 255);
    assert_eq!(alpha(&out, 18, 18), 0, "the hotspot is its top left");
    let out = drawn(&spr(), &[(1000.0, 1000.0)], look(8.0));
    assert!(out.iter().all(|&b| b == 0), "far outside is nothing");
}

#[test]
fn a_moving_cursor_leaves_a_streak_and_a_resting_one_does_not() {
    let blurred = |trail: &[(f32, f32)]| {
        let blur = Look {
            blur: 0.9,
            ..look(4.0)
        };
        drawn(&spr(), trail, blur)
    };
    let moving = blurred(&[(4.0, 4.0), (30.0, 30.0)]);
    let ghost = alpha(&moving, 18, 18);
    assert!(ghost > 0 && ghost < 200, "a faint copy, got {ghost}");
    let resting = blurred(&[(30.0, 30.0); 6]);
    assert_eq!(resting, drawn(&spr(), &[(30.0, 30.0)], look(4.0)));
    let faded = Look {
        alpha: 0.5,
        ..look(8.0)
    };
    let faded = drawn(&spr(), &[(20.0, 20.0)], faded);
    assert!(
        alpha(&faded, 24, 24).abs_diff(128) <= 1,
        "it fades with the screen"
    );
    let sharp = drawn(&spr(), &[(4.0, 4.0), (30.0, 30.0)], look(4.0));
    assert_eq!(alpha(&sharp, 6, 6), 0, "no blur, no streak");
}

#[test]
fn a_pose_turns_and_swells_it() {
    let posed = |angle_deg, scale| {
        let pose = BusyPose {
            frame: 0,
            angle_deg,
            scale,
        };
        drawn(&checker(), &[(20.0, 20.0)], Look { pose, ..look(8.0) })
    };
    let still = posed(0.0, 1.0);
    assert_ne!(posed(90.0, 1.0), still);
    assert_ne!(posed(0.0, 1.2), still);
}
