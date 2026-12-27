use super::super::space::{put, FLAT};
use super::*;

const OUT: (u32, u32) = (1920, 1080);
const PANEL: RectF = RectF {
    x: 200.0,
    y: 90.0,
    w: 1500.0,
    h: 820.0,
};

fn plain() -> View {
    View {
        zoom: 1.0,
        cx: 960.0,
        cy: 540.0,
    }
}

fn close(a: P2, b: P2) {
    assert!(
        (a[0] - b[0]).abs() < 0.05 && (a[1] - b[1]).abs() < 0.05,
        "{a:?} is not {b:?}"
    );
}

#[test]
fn a_window_that_does_not_move_lies_exactly_on_its_place() {
    let u = Units::of(PANEL, 12.0, OUT);
    let m = u.plane(&FLAT, plain());
    close(put(&m, [0.0, 0.0]), [200.0, 90.0]);
    close(put(&m, u.win), [1700.0, 910.0]);
}

#[test]
fn units_are_the_same_size_on_every_screen() {
    let shapes = [(1500.0, 820.0), (400.0, 1200.0), (3000.0, 900.0)];
    for (w, h) in shapes {
        let u = Units::of(
            RectF {
                x: 0.0,
                y: 0.0,
                w,
                h,
            },
            0.0,
            OUT,
        );
        assert!((u.win[0] * u.win[1] - AREA).abs() < 20.0, "{:?}", u.win);
        assert!((u.win[0] / u.win[1] - w / h).abs() < 1e-3);
    }
}

#[test]
fn a_place_in_the_picture_and_in_the_window_are_the_same_point() {
    let u = Units::of(PANEL, 0.0, OUT);
    let at = [733.0, 481.0];
    close(put(&u.plane(&FLAT, plain()), u.from_px(at)), at);
}

#[test]
fn a_zoom_brings_its_middle_to_the_middle_of_the_picture() {
    let u = Units::of(PANEL, 0.0, OUT);
    let view = View {
        zoom: 2.5,
        cx: 640.0,
        cy: 300.0,
    };
    close(
        put(&u.plane(&FLAT, view), u.from_px([640.0, 300.0])),
        [960.0, 540.0],
    );
}

#[test]
fn a_turned_window_stays_around_its_middle_and_a_far_one_is_smaller() {
    let u = Units::of(PANEL, 0.0, OUT);
    let mid = [u.win[0] / 2.0, u.win[1] / 2.0];
    let turned = Pose {
        rx: 14.0,
        ry: -25.0,
        rz: 4.0,
        ..FLAT
    };
    close(put(&u.plane(&turned, plain()), mid), u.mid);
    let width = |z: f32| {
        let m = u.plane(&Pose { z, ..FLAT }, plain());
        put(&m, [u.win[0], 0.0])[0] - put(&m, [0.0, 0.0])[0]
    };
    assert!(width(300.0) < width(0.0) && width(0.0) < width(-300.0));
}
