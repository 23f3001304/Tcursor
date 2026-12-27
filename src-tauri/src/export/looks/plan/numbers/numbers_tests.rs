use super::*;
use crate::export::looks::core::space::put as onto;
use crate::export::looks::plan::window::shared::{share, Shared};
use crate::export::types::RectF;

fn geo(zoom: f32) -> Geo {
    let panel = RectF {
        x: 192.0,
        y: 108.0,
        w: 1536.0,
        h: 864.0,
    };
    Geo {
        units: Units::of(panel, 12.0, (1920, 1080)),
        view: View {
            zoom,
            cx: 960.0,
            cy: 540.0,
        },
        pointer: [300.0, 200.0],
        was: None,
        secs: 1.5,
    }
}

fn none() -> Shared {
    share(&[], [0.0; 2])
}

fn mat(u: &U, at: usize) -> Mat {
    std::array::from_fn(|r| std::array::from_fn(|c| u.0[at + r][c] as f64))
}

#[test]
fn the_shader_finds_the_window_where_the_recording_puts_it() {
    let g = geo(1.0);
    let u = numbers(&g, None, &none(), Role::default());
    let inv = mat(&u, row::INV);
    for (px, unit) in [([192.0, 108.0], [0.0, 0.0]), ([1728.0, 972.0], g.units.win)] {
        let got = onto(&inv, px);
        let off = (got[0] - unit[0]).abs() + (got[1] - unit[1]).abs();
        assert!(off < 0.05, "{got:?} is not {unit:?}");
    }
    assert_eq!(u.0[row::SIZE], [1920.0, 1080.0, 1.5, 0.0]);
    assert_eq!([u.0[row::WIN][0], u.0[row::WIN][1]], g.units.win);
}

#[test]
fn only_the_pass_with_the_pen_paints_the_pointer() {
    let of = |pen| {
        let role = Role {
            pen,
            ..Role::default()
        };
        numbers(&geo(1.0), None, &none(), role).0[row::CUR]
    };
    assert_eq!(of(false), [300.0, 200.0, 0.0, 0.0]);
    assert_eq!(of(true)[3], 1.0);
}

#[test]
fn a_still_frame_is_sampled_once_and_a_moving_one_along_its_way() {
    let mut g = geo(2.0);
    let samples = |g: &Geo| numbers(g, None, &none(), Role::default()).0[row::MOVE];
    assert_eq!(samples(&g), [0.0, 0.0, 1.0, 1.0]);
    let was = View {
        cx: 950.0,
        ..g.view
    };
    g.was = Some((was, [290.0, 200.0]));
    assert_eq!(samples(&g), [20.0, 0.0, 1.0, SHUTTER_SAMPLES]);
}

#[test]
fn a_shape_of_the_whole_picture_does_not_follow_the_zoom() {
    let free = Role {
        free: true,
        ..Role::default()
    };
    let of = |zoom, role| mat(&numbers(&geo(zoom), None, &none(), role), row::INV);
    assert_eq!(of(1.0, free), of(3.0, free));
    assert_ne!(of(1.0, Role::default()), of(3.0, Role::default()));
}
