use crate::sound::dsp::stereo::Stereo;
use crate::sound::effects::kit::{blow, in_room, over, swell, Blow, Make, Wander};

// What a thing sounds like that passes: `top` is when it is nearest, `hz` its colour before, then and after.
struct Pass {
    top: f32,
    hz: [f32; 3],
    rise: f32,
    leave: f32,
    pan: [f32; 2],
    room: f32,
}

fn pass(m: &Make, name: &str, p: Pass) -> Stereo {
    let mut c = m.chance(name);
    let up = m.up() * c.within(0.92, 1.09);
    let shake = Wander::new(&mut c, m.secs, 11.0);
    let hz = p.hz.map(|h| h * up);
    let pan = |t: f32| {
        let k = crate::sound::dsp::curve::smooth((t - p.top) * 2.6 + 0.5);
        p.pan[0] + (p.pan[1] - p.pan[0]) * k
    };
    let loud = |t: f32| swell(t, p.top, p.rise, p.leave) * (1.0 + 0.16 * shake.at(t * m.secs));
    let mut out = blow(m.len(), &mut c, 0.35, |t| Blow {
        hz: over(t, p.top, hz),
        q: 1.15,
        loud: loud(t),
        pan: pan(t),
    });
    let bright = m.by(0.16, 0.42);
    let air = blow(m.len(), &mut c, 0.6, |t| Blow {
        hz: over(t, p.top, hz.map(|h| (h * 3.6).min(9_500.0))),
        q: 0.7,
        loud: loud(t).powf(1.6) * bright,
        pan: pan(t),
    });
    let body = blow(m.len(), &mut c, 0.15, |t| Blow {
        hz: over(t, p.top, [90.0 * up, 190.0 * up, 80.0 * up]),
        q: 0.8,
        loud: loud(t).powf(1.3) * m.by(0.35, 1.1),
        pan: pan(t) * 0.4,
    });
    out.add(&air, 0, 1.0);
    out.add(&body, 0, 1.0);
    in_room(&mut out, 0.5, p.room);
    out
}

pub fn short(m: &Make) -> Stereo {
    let p = Pass {
        top: 0.54,
        hz: [210.0, m.by(1_500.0, 2_300.0), 300.0],
        rise: 2.2,
        leave: 1.7,
        pan: [-0.12, 0.12],
        room: 0.22,
    };
    pass(m, "whoosh", p)
}

pub fn long(m: &Make) -> Stereo {
    let p = Pass {
        top: 0.6,
        hz: [120.0, m.by(900.0, 1_500.0), 170.0],
        rise: 2.3,
        leave: 1.5,
        pan: [-0.2, 0.2],
        room: 0.3,
    };
    pass(m, "whoosh-long", p)
}

pub fn turn(m: &Make) -> Stereo {
    let p = Pass {
        top: 0.5,
        hz: [240.0, m.by(1_300.0, 2_000.0), 260.0],
        rise: 1.6,
        leave: 1.6,
        pan: [-0.85, 0.85],
        room: 0.22,
    };
    pass(m, "whoosh-turn", p)
}

pub fn whip(m: &Make) -> Stereo {
    let p = Pass {
        top: 0.62,
        hz: [620.0, m.by(2_600.0, 3_600.0), 900.0],
        rise: 2.6,
        leave: 2.4,
        pan: [-0.3, 0.3],
        room: 0.12,
    };
    pass(m, "whip", p)
}
