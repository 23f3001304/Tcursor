use super::side;
use crate::export::looks::core::space::{mix, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use std::f32::consts::TAU;

pub fn cloth(n: &Now) -> State {
    let e = n.c.hold(0.1, 1.4, 4.4, 5.8);
    State {
        p: e,
        deep: 0.16,
        pose: Some(Pose {
            ry: (-17.0 + n.c.sway(6.0, 5.0)) * e,
            rx: 7.0 * e,
            grow: mix(1.0, 0.94, e),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn globe(n: &Now) -> State {
    let e = n.c.hold(0.3, 1.7, 4.3, 5.7);
    let turns = (1.0 + n.o.pick("turns") as f32) * n.c.rounds(6.0);
    let lean = n.o.amount("lean");
    State {
        p: e,
        b: e,
        a: TAU * turns * n.c.steady(0.9, 5.1),
        deep: 0.45,
        pose: Some(Pose {
            rx: -26.0 * lean * e,
            rz: 22.0 * lean * e,
            grow: mix(1.0, 1.5, e),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn wet_floor(n: &Now) -> State {
    let (d, e) = (side(n, "side"), n.c.hold(0.1, 1.5, 4.5, 5.85));
    State {
        p: e,
        a: mix(0.66, 0.235, e),
        pose: Some(Pose {
            ry: (-24.0 * d + n.c.sway(6.0, 9.0)) * e,
            grow: mix(1.0, 0.74, e),
            y: -58.0 * e,
            z: 60.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn echo(n: &Now) -> State {
    State {
        p: n.c.hold(0.1, 1.4, 4.5, 5.8),
        ..State::default()
    }
}

pub fn curved(n: &Now) -> State {
    let e = n.c.hold(0.1, 1.6, 4.4, 5.8);
    let z = if n.o.is("way", "away") { 30.0 } else { 330.0 };
    State {
        p: e * (0.55 + 0.75 * n.s),
        pose: Some(Pose {
            ry: n.c.sway(6.0, 16.0) * e,
            rx: 6.0 * e,
            grow: mix(1.0, 0.94, e),
            z: z * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn gallery(n: &Now) -> State {
    let e = n.c.hold(0.1, 1.7, 4.4, 5.8);
    State {
        p: e,
        pose: Some(Pose {
            ry: (-12.0 + n.c.sway(6.0, 9.0)) * e,
            rx: 3.0 * e,
            grow: mix(1.0, 0.66 - 0.1 * n.s, e),
            y: -64.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}
