use super::gear::{look, Gear};
use crate::export::looks::core::space::{mix, smooth, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};

const fn click(key: &'static str) -> Gear {
    look(key, |_| State::default()).time(4.5, 1.0, 3.6).fx(key)
}

pub const LOOKS: &[Gear] = &[
    click("jelly"),
    click("water"),
    click("splash"),
    click("light"),
    click("crack"),
    click("flip-tiles"),
    click("black-hole"),
    click("lightning"),
    click("ink"),
    click("confetti").dabs("confetti", |o| (120.0 + 900.0 * o.amount("many")) as u32),
    click("sparks").dabs("sparks", |_| 760),
    look("push", push).time(4.5, 1.0, 3.6),
    look("blocks", blocks)
        .time(4.5, 1.0, 3.6)
        .join(0.25)
        .mesh("blocks", |_| (36, 1296)),
    click("shockwave"),
    click("frost"),
    click("force-field").fx("shield"),
    click("pop-lines").fx("burst"),
    click("fireworks").fx("night").dabs("fireworks", |_| 900),
    click("bubbles")
        .fx("copy")
        .dabs("bubbles", |o| (14.0 + 110.0 * o.amount("many")) as u32),
    click("flower"),
    click("dot-field").fx("dots"),
    click("pixel-wave").fx("pixels"),
    click("smoke"),
    click("reactions")
        .fx("copy")
        .dabs("reactions", |o| (8.0 + 60.0 * o.amount("many")) as u32),
];

// The whole window swings back from the finger, as if it hung on springs.
fn push(n: &Now) -> State {
    let (bounce, deep) = (n.o.amount("bounce"), n.o.amount("deep"));
    let [mx, my] = n.mid();
    let (mut rx, mut ry, mut z, mut on) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for h in n.hits {
        let a = h.age;
        let v = if a < 0.14 {
            smooth(a, 0.0, 0.14)
        } else {
            (-mix(4.6, 0.8, bounce) * (a - 0.14)).exp() * (8.6 * (a - 0.14)).cos()
        };
        let gone = smooth(a, 2.0, 2.6);
        let v = v * (1.0 - gone);
        ry += (h.at[0] - mx) / mx * v;
        rx -= (h.at[1] - my) / my * v;
        z += v;
        let fade = (-mix(4.2, 0.6, bounce) * (a - 0.35).max(0.0)).exp();
        on = on.max(fade.min(1.0) * smooth(a, 0.0, 0.1) * (1.0 - gone));
    }
    let k = (14.0 + 26.0 * n.s) * mix(0.4, 1.6, deep);
    State {
        pose: Some(Pose {
            rx: rx * k * 0.7,
            ry: ry * k,
            z: (z.max(0.0) * 150.0 + 40.0) * on,
            ..FLAT
        }),
        slab: 13.0 * on,
        sheen: 0.5 * on,
        sheen_at: 0.2 + ry * 1.4,
        back: 0.7 * on,
        ..State::default()
    }
}

fn blocks(n: &Now) -> State {
    let e = n.c.hold(0.05, 0.9, 3.7, 4.45);
    let pose = n.o.is("lie", "lying-down").then_some(Pose {
        rx: 40.0 * e,
        spin: -20.0 * e,
        grow: mix(1.0, 0.82, e),
        y: 16.0 * e,
        ..FLAT
    });
    State {
        pose,
        ..State::default()
    }
}
