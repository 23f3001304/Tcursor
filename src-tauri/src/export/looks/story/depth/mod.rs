mod flat;
mod round;
mod screens;
mod shapes;

use super::gear::{look, Gear, Shares, Tell};
use crate::export::looks::core::space::mix;
use crate::export::looks::core::state::Now;

const fn space(key: &'static str, tell: Tell) -> Gear {
    look(key, tell).time(6.0, 2.0, 4.0)
}

pub const LOOKS: &[Gear] = &[
    space("tilt", flat::tilt),
    space("close-up", flat::close_up).fx("close-up"),
    look("lift", flat::lift)
        .time(5.0, 1.6, 3.4)
        .fx("lift")
        .shares(Shares::Rest),
    space("soft-focus", flat::soft_focus)
        .fx("soft-focus")
        .shares(Shares::Pass),
    space("vertigo", flat::vertigo).time(6.0, 2.6, 3.6),
    space("endless", flat::endless).fx("endless").loose(),
    space("layers", shapes::layers)
        .join(0.25)
        .mesh("layers", |_| (36, 8))
        .fit(0.86),
    space("pop-up-book", shapes::pop_up)
        .time(6.0, 2.6, 3.9)
        .join(0.25)
        .mesh("pop-up", |_| (36, 8))
        .fit(0.88),
    space("skyline", shapes::skyline)
        .time(6.0, 2.3, 3.7)
        .mesh("skyline", |_| (30, 2304))
        .fit(0.88),
    space("unfold", shapes::unfold)
        .time(6.0, 2.4, 6.0)
        .join(0.35)
        .mesh("unfold", |o| (6, [4, 6, 8, 12][o.pick("folds").min(3)])),
    space("glass-block", shapes::glass)
        .join(0.5)
        .mesh("glass", |_| (6, 24)),
    space("assemble", shapes::assemble)
        .time(6.0, 2.7, 3.55)
        .join(0.35)
        .mesh("swarm", |o| {
            let n = mix(40.0, 12.0, o.amount("size")).floor();
            (36, (n * (n * 0.5622).ceil()) as u32)
        }),
    space("apart", shapes::apart).mesh("slices", |o| {
        let n = mix(5.0, 21.0, o.amount("many")).floor();
        let rows = if o.is("kind", "tiles") {
            (n * 0.5).ceil()
        } else {
            1.0
        };
        (6, (n * rows) as u32)
    }),
    space("cloth", round::cloth)
        .mesh("cloth", |_| (27_000, 1))
        .fit(0.93),
    space("globe", round::globe)
        .mesh("globe", |_| (33_600, 1))
        .fit(0.74)
        .loose(),
    space("wet-floor", round::wet_floor).mesh("wet-floor", |_| (6, 2)),
    space("echo", round::echo).mesh("echo", |_| (6, 16)),
    space("curved-screen", round::curved)
        .mesh("curve", |_| (384, 1))
        .fit(0.95),
    space("gallery", round::gallery)
        .join(0.6)
        .mesh("gallery", |_| (36, 7)),
    space("box", screens::cube)
        .time(6.0, 1.3, 4.7)
        .mesh("box", |_| (6, 6))
        .fit(0.84)
        .loose(),
    space("carousel", screens::carousel)
        .time(6.0, 1.1, 4.9)
        .mesh("carousel", |_| (6, 10))
        .fit(0.92)
        .loose(),
    space("tunnel", screens::tunnel)
        .time(6.0, 1.5, 4.5)
        .mesh("tunnel", |_| (6, 41))
        .loose(),
    space("spiral", screens::spiral)
        .time(6.0, 1.1, 4.9)
        .mesh("spiral", |_| (6, 15))
        .fit(0.86)
        .loose(),
    space("stack", screens::stack)
        .time(6.0, 0.95, 4.85)
        .mesh("deck", |_| (6, 11))
        .fit(0.92)
        .loose(),
];

fn side(n: &Now, key: &str) -> f32 {
    if n.o.pick(key) == 1 {
        -1.0
    } else {
        1.0
    }
}
