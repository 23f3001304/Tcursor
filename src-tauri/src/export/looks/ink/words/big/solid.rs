use crate::export::looks::core::space::{mix, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::style;
use crate::export::looks::ink::letters::block::{Align, Room};
use crate::export::looks::ink::pen::Pen;

// Solid letters: the sheet with the words is stacked in space by the shape `letters`.
pub fn tell(n: &Now) -> State {
    let c = &n.c;
    let (e, a) = (c.hold(0.2, 1.5, 4.3, 5.2), c.smooth(0.2, 1.6));
    let z = 1.0 - c.smooth(4.3, 5.25);
    let far = (n.room[3] - n.room[1]) / 938.0;
    let falls = n.o.is("turn", "falls-in");
    let ry = match n.o.pick("turn") {
        1 => -360.0 * c.rounds(5.4) * c.steady(0.4, 4.9),
        2 => -70.0 * (1.0 - a),
        _ => -26.0 + c.sway(5.4, 22.0),
    };
    let drop = if falls { 1.0 - a } else { 0.0 };
    State {
        p: e,
        b: 0.49 * e,
        blur: 0.0065 * e,
        stand: Some(Pose {
            rx: 14.0 - 80.0 * drop,
            ry,
            rz: -3.0,
            y: (-900.0 * drop + 700.0 * (1.0 - z)) * far,
            z: (1.0 - a) * 500.0,
            grow: (a * mix(0.4, 1.0, z)).max(0.001),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn ink(pen: &mut Pen, n: &Now, s: &State) {
    let [w, h] = pen.page.size;
    let room = Room {
        wide: w * 0.8125,
        high: h * 0.62,
        rows: 4,
    };
    let b = pen.set(
        said(n, "text"),
        style(&n.o),
        250.0 + 200.0 * n.s,
        room,
        Align::Middle,
    );
    if let Some(tone) = n.o.colour("colour").filter(|_| s.p > 0.0) {
        pen.write(&b, w / 2.0, h / 2.0, tone);
    }
}
