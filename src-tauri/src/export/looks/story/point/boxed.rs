use crate::export::looks::core::space::{mix, over};
use crate::export::looks::core::state::{Glass, Now, State};

fn at_box(n: &Now, w: f32, h: f32, corner: f32) -> State {
    let r = n.part(w, h);
    let most = (r[2] - r[0]).min(r[3] - r[1]) / 2.0;
    State {
        rect: r,
        corner: corner.min(most),
        ..State::default()
    }
}

pub fn magnifier(n: &Now) -> State {
    let on = n.c.hold(0.05, 0.55, 3.4, 3.9);
    State {
        glass: Some(Glass {
            at: n.follow,
            on: on + (on * std::f32::consts::PI).sin() * 0.06,
            size: 0.42 * mix(0.25, 0.75, n.o.amount("size")),
        }),
        ..State::default()
    }
}

pub fn stage_light(n: &Now) -> State {
    State {
        glass: Some(Glass {
            at: n.follow,
            on: 1.0,
            size: 0.215,
        }),
        p: n.c.hold(0.05, 0.85, 3.2, 3.9),
        ..State::default()
    }
}

pub fn neon(n: &Now) -> State {
    State {
        p: n.c.smooth(0.35, 1.25),
        a: n.c.smooth(1.25, 1.85),
        b: n.c.hold(0.05, 0.55, 3.9, 4.45),
        ..at_box(n, 330.0, 100.0, 26.0)
    }
}

pub fn target(n: &Now) -> State {
    State {
        p: over(n.c.smooth(0.15, 1.1), 0.7),
        a: (-((n.c.t - 1.13) / 0.13).powi(2)).exp(),
        b: n.c.hold(0.0, 0.3, 3.95, 4.4),
        ..at_box(n, 310.0, 80.0, 20.0)
    }
}

pub fn fire(n: &Now) -> State {
    State {
        p: n.c.hold(0.05, 1.0, 3.7, 4.45),
        ..at_box(n, 330.0, 100.0, 22.0)
    }
}

pub fn x_ray(n: &Now) -> State {
    State {
        p: n.c.hold(0.05, 1.8, 2.75, 4.45),
        ..State::default()
    }
}

pub fn colour_pop(n: &Now) -> State {
    State {
        p: n.c.hold(0.05, 1.5, 3.2, 4.4),
        ..at_box(n, 420.0, 260.0, 18.0)
    }
}
