use super::side;
use crate::export::looks::core::space::{clamp01, hold, mix, over, Pose, FLAT};
use crate::export::looks::core::state::{Card, Now, State};
use std::f32::consts::TAU;

// Parts of a window nobody marked: a bar on the left, the main area, its foot, a title, a button.
// Each is left, top, right, bottom as a share of the window, then how high it rises.
const PARTS: [[f32; 5]; 7] = [
    [0.0, 0.0, 0.21, 1.0, 46.0],
    [0.24, 0.213, 0.97, 0.83, 100.0],
    [0.738, 0.873, 0.97, 0.957, 215.0],
    [0.238, 0.059, 0.48, 0.173, 150.0],
    [0.238, 0.864, 0.637, 0.965, 130.0],
    [0.886, 0.053, 0.972, 0.12, 190.0],
    [0.012, 0.128, 0.198, 0.204, 120.0],
];

// The window itself, then what lies on it. A part inside another one rises higher than that one.
fn cards(n: &Now) -> Vec<Card> {
    let [w, h] = n.win;
    let own = n.parts.iter().enumerate().map(|(i, &rect)| {
        let inside = |b: &&[f32; 4]| {
            b[0] <= rect[0] && b[1] <= rect[1] && b[2] >= rect[2] && b[3] >= rect[3]
        };
        let below = n.parts.iter().filter(inside).count() as f32 - 1.0;
        (rect, 90.0 + 75.0 * below + 12.0 * i as f32)
    });
    let guess = PARTS.iter().map(|p| {
        let rect = [p[0] * w, p[1] * h, p[2] * w, p[3] * h];
        (rect, p[4])
    });
    let of = |(rect, up): ([f32; 4], f32)| Card {
        rect,
        up,
        corner: 14.0,
    };
    let whole = Card {
        rect: [0.0, 0.0, w, h],
        up: 0.0,
        corner: n.corner,
    };
    let rest: Vec<Card> = if n.parts.is_empty() {
        guess.map(of).collect()
    } else {
        own.take(7).map(of).collect()
    };
    std::iter::once(whole).chain(rest).collect()
}

fn standing(n: &Now, e: f32, lie: Pose, up: Pose) -> Option<Pose> {
    let at = if n.o.is("lie", "lying-down") { lie } else { up };
    Some(Pose {
        grow: mix(1.0, at.grow, e),
        rx: at.rx * e,
        ry: at.ry * e,
        spin: at.spin * e,
        x: at.x * e,
        y: at.y * e,
        z: at.z * e,
        ..FLAT
    })
}

pub fn layers(n: &Now) -> State {
    let (d, e) = (side(n, "side"), n.c.hold(0.15, 1.9, 4.3, 5.8));
    let angle = n.o.amount("angle");
    let high = (0.35 + 1.1 * n.s) * 2.0 * n.o.amount("high");
    let up = |i: f32| {
        let (a, b) = (0.55 + i * 0.09, 1.7 + i * 0.09);
        let (c, d) = (4.0 - i * 0.03, 5.1 - i * 0.03);
        over(hold(n.c.t, a, b.min(2.0), c.max(4.0), d), 0.9) * high
    };
    let mut parts = cards(n);
    for (i, c) in parts.iter_mut().enumerate().skip(1) {
        c.up *= up(i as f32 * 0.7);
    }
    let lie = Pose {
        rx: mix(40.0, 68.0, angle),
        spin: -33.0 * d + n.c.sway(6.0, 9.0),
        grow: 0.80,
        y: 62.0,
        z: 120.0,
        ..FLAT
    };
    let upright = Pose {
        rx: 26.0 * (angle - 0.2),
        ry: -30.0 * d + n.c.sway(6.0, 8.0),
        grow: 0.88,
        x: 40.0 * d,
        z: 120.0,
        ..FLAT
    };
    State {
        p: e,
        cards: parts,
        pose: standing(n, e, lie, upright),
        ..State::default()
    }
}

pub fn pop_up(n: &Now) -> State {
    const OPEN: [f32; 8] = [0.0, 0.62, 1.32, 1.36, 1.28, 1.36, 0.95, 1.1];
    let (d, e) = (side(n, "side"), n.c.hold(0.15, 1.5, 4.5, 5.8));
    let angle = n.o.amount("angle");
    let lies = n.o.is("lie", "lying-down");
    let open = (0.62 + 0.63 * n.o.amount("open")) * if lies { 1.0 } else { 0.42 };
    let mut parts = cards(n);
    let guessed = n.parts.is_empty();
    for (i, c) in parts.iter_mut().enumerate().skip(1) {
        let late = i as f32 * 0.13;
        let e = over(hold(n.c.t, 0.8 + late, 1.6 + late, 4.1, 5.0), 1.6);
        let most = if guessed && i == 1 { 0.0 } else { OPEN[i] };
        c.up = e * most * open;
    }
    let lie = Pose {
        rx: mix(46.0, 66.0, angle),
        spin: -24.0 * d + n.c.sway(6.0, 9.0),
        grow: 0.82,
        y: 66.0,
        z: 60.0,
        ..FLAT
    };
    let upright = Pose {
        rx: 26.0 * (angle - 0.2),
        ry: -24.0 * d + n.c.sway(6.0, 8.0),
        grow: 0.88,
        z: 100.0,
        ..FLAT
    };
    State {
        p: e,
        cards: parts,
        pose: standing(n, e, lie, upright),
        ..State::default()
    }
}

pub fn skyline(n: &Now) -> State {
    let (d, e) = (side(n, "side"), n.c.hold(0.1, 1.8, 4.4, 5.85));
    let lie = Pose {
        rx: 52.0,
        spin: -32.0 * d + n.c.sway(6.0, 12.0),
        grow: 0.80,
        y: 52.0,
        z: 80.0,
        ..FLAT
    };
    let upright = Pose {
        rx: 10.0,
        ry: -22.0 * d + n.c.sway(6.0, 10.0),
        grow: 0.86,
        z: 160.0,
        ..FLAT
    };
    State {
        p: n.c.hold(0.4, 2.2, 3.9, 5.4),
        pose: standing(n, e, lie, upright),
        ..State::default()
    }
}

pub fn unfold(n: &Now) -> State {
    let t = &n.c;
    let k = t.smooth(0.0, 0.5) * (1.0 - t.smooth(0.8, 2.3));
    State {
        p: t.smooth(0.25, 2.2),
        pose: Some(Pose {
            ry: 24.0 * k,
            rx: 14.0 * k,
            rz: -5.0 * k,
            grow: mix(1.0, 0.84, k),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn glass(n: &Now) -> State {
    let e = n.c.hold(0.1, 1.6, 4.4, 5.8);
    State {
        p: e,
        sheen_at: mix(-0.8, 0.8, n.c.part()),
        pose: Some(Pose {
            ry: (-20.0 - 14.0 * n.s + n.c.sway(6.0, 10.0)) * e,
            rx: 15.0 * e,
            rz: 3.0 * e,
            grow: mix(1.0, 0.88, e),
            z: 60.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn assemble(n: &Now) -> State {
    let (t, e) = (n.c.t, n.c.hold(0.2, 1.6, 3.6, 5.6));
    State {
        p: clamp01((t - 0.15) / 2.5),
        pose: Some(Pose {
            ry: (-24.0 + n.c.sway(6.0, 10.0)) * e,
            rx: 10.0 * e,
            grow: mix(1.0, 0.9, e),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn apart(n: &Now) -> State {
    let e = n.c.hold(0.1, 0.9, 5.0, 5.9);
    let turn = n.c.part() * n.c.rounds(6.0) * TAU;
    State {
        p: e * (0.4 + n.s),
        pose: Some(Pose {
            ry: 34.0 * turn.sin() * e,
            rx: 7.0 * (2.0 * turn).sin() * e,
            grow: mix(1.0, 0.84, e),
            z: 60.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}
