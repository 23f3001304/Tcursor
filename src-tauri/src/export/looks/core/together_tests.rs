use super::*;
use crate::export::looks::core::units::{Units, View};
use crate::export::types::RectF;

const MID: P2 = [667.0, 375.0];
const TILT: Pose = Pose {
    rx: 13.0,
    ry: -27.0,
    rz: 3.0,
    x: -34.0,
    z: 40.0,
    ..FLAT
};

fn close(e: f32) -> Pose {
    let f = [300.0, 200.0];
    Pose {
        rx: 46.0 * e,
        rz: -20.0 * e,
        grow: 1.0 + 1.15 * e,
        fov: 34.0,
        at: Some(f),
        to: Some(mix2(f, [667.0, 408.0], e)),
        ..FLAT
    }
}

// Where the four corners of a box in the window end up.
fn corners(p: &Pose, [x0, y0, x1, y1]: [f32; 4]) -> Vec<f32> {
    let rect = RectF {
        x: 192.0,
        y: 108.0,
        w: 1536.0,
        h: 864.0,
    };
    let units = Units::of(rect, 0.0, (1920, 1080));
    let view = View {
        zoom: 1.0,
        cx: 960.0,
        cy: 540.0,
    };
    let m = units.plane(p, view);
    let at = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]];
    at.iter()
        .flat_map(|&c| crate::export::looks::core::space::put(&m, c))
        .collect()
}

fn off(a: &Pose, b: &Pose, on: [f32; 4]) -> f32 {
    let (a, b) = (corners(a, on), corners(b, on));
    let each = a.iter().zip(&b).map(|(a, b)| (a - b).abs());
    each.fold(0.0, f32::max)
}

fn far(a: &Pose, b: &Pose) -> f32 {
    off(a, b, [0.0, 0.0, 1334.0, 750.0])
}

fn both(a: Pose, b: Pose) -> Pose {
    together(&[(a, false), (b, false)], MID)
}

#[test]
fn one_pose_alone_stays_as_it_is() {
    let steep = Pose {
        rx: 89.0,
        ry: 400.0,
        grow: 9.0,
        ..close(0.7)
    };
    assert_eq!(together(&[(steep, false)], MID), steep);
    assert_eq!(
        together(&[(FLAT, false), (steep, false), (FLAT, true)], MID),
        steep
    );
    assert_eq!(together(&[], MID), FLAT);
}

#[test]
fn two_poses_add_their_turns_and_multiply_their_sizes() {
    let a = Pose {
        rx: 10.0,
        grow: 0.8,
        ..FLAT
    };
    let b = Pose {
        rx: 5.0,
        ry: -3.0,
        spin: 7.0,
        grow: 1.5,
        ..FLAT
    };
    let c = both(a, b);
    assert_eq!((c.rx, c.ry, c.spin), (15.0, -3.0, 7.0));
    assert!((c.grow - 1.2).abs() < 1e-5);
}

#[test]
fn nothing_jumps_when_a_second_pose_comes_or_goes() {
    for (stays, comes) in [
        (TILT, close(1e-5)),
        (close(1.0), TILT.part(1e-5)),
        (close(1.0), close(1e-5)),
        (TILT, TILT.part(1e-5)),
        (close(0.3), TILT.part(1e-5)),
    ] {
        let px = far(&stays, &both(stays, comes)).max(far(&stays, &both(comes, stays)));
        assert!(px < 0.4, "{px} px: {stays:?} and {comes:?}");
    }
}

#[test]
fn the_way_from_one_to_both_is_as_even_as_the_way_to_one() {
    // What the close-up shows. The corners of the window are behind the viewer by then.
    let seen = [200.0, 100.0, 450.0, 350.0];
    let most = |of: &dyn Fn(f32) -> Pose| {
        let at = |i: usize| of(i as f32 / 200.0);
        let steps = (1..=200).map(|i| off(&at(i - 1), &at(i), seen));
        steps.fold(0.0, f32::max)
    };
    let (alone, with) = (most(&close), most(&|e| both(TILT, close(e))));
    assert!(with < alone * 3.0, "{with} px, {alone} px alone");
}

#[test]
fn a_close_up_keeps_its_place_when_the_window_leans_too() {
    let c = both(close(1.0), TILT);
    assert_eq!((c.at, c.to), (close(1.0).at, close(1.0).to));
}

#[test]
fn many_together_never_turn_the_window_away() {
    let steep = Pose {
        rx: 60.0,
        ry: 50.0,
        grow: 2.1,
        ..FLAT
    };
    let small = Pose { grow: 0.5, ..FLAT };
    let c = together(&[(steep, false); 4], MID);
    assert!(c.rx <= 78.0 && c.ry <= 75.0 && c.grow <= 2.8, "{c:?}");
    let c = together(&[(small, false); 4], MID);
    assert!(c.grow >= 0.42, "{c:?}");
}

#[test]
fn a_shape_that_turns_around_is_not_held_back() {
    let turns = Pose { ry: 200.0, ..FLAT };
    let c = together(&[(turns, true), (TILT, false)], MID);
    assert_eq!(c.ry, 173.0);
    let done = Pose { ry: 360.0, ..FLAT };
    assert!(far(&TILT, &together(&[(done, true), (TILT, false)], MID)) < 0.1);
}

#[test]
fn a_part_of_a_pose_goes_from_nothing_to_all_of_it() {
    assert!(far(&FLAT, &close(1.0).part(0.0)) < 0.01);
    assert_eq!(close(1.0).part(1.0), close(1.0));
    let half = Pose { ry: 350.0, ..FLAT };
    assert_eq!(half.part(0.5).ry, -5.0);
}
