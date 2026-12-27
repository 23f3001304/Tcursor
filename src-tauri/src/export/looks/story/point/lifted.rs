use crate::export::looks::core::space::{mix, over, Pose, FLAT};
use crate::export::looks::core::state::{Hit, Now, State};

pub fn hologram(n: &Now) -> State {
    let e = n.c.hold(0.1, 1.1, 3.55, 4.4);
    let r = n.part(420.0, 120.0);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let half = (r[3] - r[1]) / 2.0;
    let rise = mix(186.0, 516.0, n.o.amount("high"));
    let top = (cy - rise).max(half + 20.0).min(cy - half * 0.3 - 110.0);
    let bob = n.c.sway(2.6, 5.0) * e;
    let to = [cx - 50.0 * e, mix(cy, top, e) + bob];
    let beam = |at| Hit { at, age: 1.0 };
    State {
        rect: r,
        corner: half.min(22.0),
        lift: e,
        card: Some(Pose {
            at: Some([cx, cy]),
            to: Some(to),
            grow: 1.0 + (0.04 + 0.2 * n.s) * e,
            rx: 9.0 * e,
            ry: n.c.sway(5.0, 12.0) * e,
            ..FLAT
        }),
        hits: Some(vec![
            beam([cx, r[1] + 6.0]),
            beam([to[0], to[1] + half - 2.0]),
        ]),
        ..State::default()
    }
}

pub fn sticker(n: &Now) -> State {
    let e = n.c.hold(0.1, 0.95, 3.6, 4.4);
    let r = n.part(420.0, 150.0);
    let (at, m) = ([(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0], n.mid());
    let (hw, hh) = ((r[2] - r[0]) / 2.0, (r[3] - r[1]) / 2.0);
    let curl = (20.0 + 220.0 * n.o.amount("curl") * (0.4 + n.s)).min((hw + hh) * 0.8);
    let room = (n.win[0] * 0.47 / hw).min(n.win[1] * 0.45 / hh).max(1.0);
    State {
        rect: r,
        corner: hh.min(26.0),
        lift: e,
        b: curl * n.c.hold(0.65, 1.55, 3.3, 4.1),
        sheen_at: n.c.sway(5.0, 1.4),
        card: Some(Pose {
            at: Some(at),
            to: Some([mix(at[0], m[0], e), mix(at[1], m[1] + 55.0, e)]),
            grow: (1.0 + 0.2 * over(e, 1.8)).min(room),
            rz: (-5.0 + n.c.sway(2.5, 1.5)) * e,
            rx: 8.0 * e,
            ry: n.c.sway(3.4, 10.0) * e,
            ..FLAT
        }),
        hand: 1.0 - e,
        ..State::default()
    }
}
