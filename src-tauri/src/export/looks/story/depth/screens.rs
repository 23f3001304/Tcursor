use super::side;
use crate::export::looks::core::space::{mix, smooth, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use std::f32::consts::TAU;

pub fn cube(n: &Now) -> State {
    let e = n.c.hold(0.1, 1.2, 4.8, 5.85);
    let g = mix(1.0, 0.62 + 0.14 * n.s, e);
    State {
        p: e,
        deep: 0.5,
        pose: Some(Pose {
            ry: -360.0 * side(n, "way") * n.c.rounds(6.0) * n.c.steady(0.6, 5.4),
            rx: -34.0 * n.o.amount("lean") * e,
            rz: 5.0 * e,
            grow: g,
            z: n.win[0] / 2.0 * g,
            y: -14.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn carousel(n: &Now) -> State {
    let e = n.c.hold(0.05, 1.1, 4.9, 5.9);
    let turn = n.c.moves(1.1, 4.1, 0.75, 0.8) * TAU / 5.0;
    State {
        p: e,
        a: side(n, "way") * turn,
        pose: Some(Pose {
            grow: mix(1.0, 0.66, e),
            y: -56.0 * e,
            rx: -5.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn tunnel(n: &Now) -> State {
    let t = n.c.t;
    State {
        p: smooth(t, 0.1, 0.9) * (1.0 - smooth(t, 4.5, 5.3)),
        a: 9000.0 * smooth(t, 0.05, 1.5) * (1.0 - n.c.steady(1.5, 5.0)),
        ..State::default()
    }
}

pub fn spiral(n: &Now) -> State {
    let e = n.c.hold(0.05, 1.1, 4.9, 5.9);
    State {
        p: e,
        a: n.c.moves(1.0, 4.0, 0.75, 0.8) % 5.0,
        pose: Some(Pose {
            grow: mix(1.0, 0.62 + 0.12 * n.s, e),
            rx: 7.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn stack(n: &Now) -> State {
    let e = n.c.hold(0.1, 0.9, 4.85, 5.7);
    State {
        p: e,
        a: n.c.moves(0.95, 4.0, 0.76, 0.72) % 5.0,
        pose: Some(Pose {
            ry: (-16.0 - 12.0 * n.s) * e,
            rx: 14.0 * e,
            grow: mix(1.0, 0.80, e),
            y: 26.0 * e,
            x: 10.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}
