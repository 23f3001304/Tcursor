use super::side;
use crate::export::looks::core::space::{mix, smooth, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};

pub fn tilt(n: &Now) -> State {
    let e = n.c.hold(0.15, 1.7, 4.4, 5.8);
    let (d, k) = (side(n, "side"), n.s / 0.6);
    let sway = (n.c.run * 0.9).sin() * 3.0;
    State {
        pose: Some(Pose {
            ry: (-27.0 + sway) * d * e * k,
            rx: [13.0, 0.0, -13.0][n.o.pick("from").min(2)] * e * k,
            rz: 3.0 * e * k,
            x: -34.0 * d * e,
            z: 40.0 * e,
            ..FLAT
        }),
        slab: 13.0 * e,
        sheen: 1.9 * n.o.amount("shine") * e,
        sheen_at: mix(-0.75, 0.75, smooth(n.c.part(), 0.06, 0.9)),
        drift: [0.022 * e, 0.012 * e],
        back: e,
        ..State::default()
    }
}

pub fn close_up(n: &Now) -> State {
    let e = n.c.hold(0.2, 1.8, 4.5, 5.8);
    let (f, m) = (n.follow, n.mid());
    State {
        pose: Some(Pose {
            at: Some(f),
            to: Some([mix(f[0], m[0], e), mix(f[1], m[1] + 33.0, e)]),
            rx: mix(24.0, 68.0, n.o.amount("low")) * e,
            rz: (mix(-46.0, 8.0, n.o.amount("turn")) + n.c.sway(14.0, 5.0)) * e,
            ry: 6.0 * e,
            grow: mix(1.0, 2.15, e),
            fov: 34.0,
            ..FLAT
        }),
        slab: 13.0 * e,
        sheen: 0.4 * e,
        sheen_at: 0.5,
        blur: 0.042 * n.o.amount("blur") * e,
        focus: Some(f),
        drift: [0.0, 0.03 * e],
        back: e,
        ..State::default()
    }
}

pub fn lift(n: &Now) -> State {
    let e = n.c.hold(0.35, 1.35, 3.6, 4.6);
    let past = e + (e * std::f32::consts::PI).sin() * 0.05;
    let r = n.part(420.0, 150.0);
    let (at, m) = ([(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0], n.mid());
    let room = (n.win[0] * 0.94 / (r[2] - r[0]).max(1.0))
        .min(n.win[1] * 0.9 / (r[3] - r[1]).max(1.0))
        .max(1.0);
    let grow = 1.0 + 0.5 * n.o.amount("size") * (0.4 + n.s) * past;
    State {
        rect: r,
        corner: 26.0,
        lift: e,
        blur: 0.011,
        sheen_at: mix(-1.4, 1.6, n.c.smooth(0.9, 3.2)),
        card: Some(Pose {
            at: Some(at),
            to: Some([mix(at[0], m[0], e), mix(at[1], m[1] + 40.0, e)]),
            grow: grow.min(room),
            rx: 9.0 * e * (1.0 - 0.6 * n.c.smooth(1.2, 3.0)),
            ry: -5.0 * e,
            ..FLAT
        }),
        hand: 1.0 - e,
        ..State::default()
    }
}

pub fn soft_focus(n: &Now) -> State {
    State {
        rect: n.part(330.0, 230.0),
        corner: 24.0,
        lift: n.c.hold(0.2, 1.0, 5.0, 5.8),
        blur: 0.0165,
        ..State::default()
    }
}

pub fn vertigo(n: &Now) -> State {
    let e = n.c.hold(0.4, 2.6, 3.6, 5.6);
    State {
        far: mix(1.0, 1.4 + 2.4 * n.o.amount("much") * (0.4 + n.s), e),
        dark: 0.25 * e,
        pose: Some(Pose {
            grow: mix(1.0, 1.05, e),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn endless(n: &Now) -> State {
    let turns = (1.0 + 3.0 * n.o.amount("speed")).round() * n.c.rounds(6.0);
    let span = n.c.len;
    let from = smooth(0.0, -1.5, span + 1.5);
    State {
        p: n.c.hold(0.05, 0.6, 5.3, 5.95),
        a: turns * (smooth(n.c.run, -1.5, span + 1.5) - from),
        ..State::default()
    }
}
