use super::gear::{look, Gear};
use crate::export::looks::core::state::{Now, State};

const fn light(key: &'static str) -> Gear {
    look(key, |_| State::default()).fx(key)
}

pub const LOOKS: &[Gear] = &[
    look("sunlight", sunlight).fx("sunlight"),
    light("glow"),
    light("film"),
    look("living-waves", waves),
    look("glowing-window", |_| State {
        dark: 0.35,
        ..State::default()
    })
    .fx("ambient"),
    light("sunbeams"),
    light("northern-lights").fx("aurora").behind(),
    light("water-light").fx("caustics"),
    light("rainbow").fx("prism"),
    light("edge-light"),
    light("city-lights")
        .fx("copy")
        .dabs("bokeh", |o| (12.0 + 90.0 * o.amount("many")) as u32),
    light("mirror-ball"),
    light("rain-on-glass").fx("rain"),
    look("a-day-passes", day).fx("day"),
    light("lens-flare").fx("flare"),
    light("two-lights"),
    light("in-the-air").fx("air").dabs("air", |o| {
        let thick = [1.4, 0.35, 1.0, 0.45][o.pick("kind").min(3)];
        (30.0 + 420.0 * o.amount("many") * thick) as u32
    }),
    light("old-screen"),
    light("light-leak").fx("leak"),
    light("motion-blur"),
];

fn sunlight(n: &Now) -> State {
    State {
        flip: [n.o.pick("side") as f32, 0.0],
        ..State::default()
    }
}

fn waves(n: &Now) -> State {
    State {
        sea: Some([n.o.amount("sun"), n.o.amount("speed")]),
        ..State::default()
    }
}

// One day over the whole block, however long it is. The shader's day lasts six seconds.
fn day(n: &Now) -> State {
    State {
        time: Some(n.c.part().min(0.9995) * 6.0),
        ..State::default()
    }
}
