use super::gear::{look, Gear, Tell};
use crate::export::looks::core::space::{clamp01, mix, over, smooth, soft};
use crate::export::looks::core::state::{Now, State};

const fn cut(key: &'static str) -> Gear {
    look(key, sideways).fx(key)
}

const fn shape(key: &'static str, tell: Tell) -> Gear {
    look(key, tell).fx("")
}

pub const LOOKS: &[Gear] = &[
    cut("silk"),
    look("whip", whip).fx("whip"),
    look("fly-through", fly_through).fx("fly-through"),
    shape("page-turn", softly).mesh("page-turn", |_| (30_720, 1)),
    shape("shatter", plain).mesh("shatter", |_| (3, 528)),
    shape("dust", sideways).mesh("dust", |_| (6, 14_400)),
    look("portal", portal).fx("portal").dabs("portal", |_| 800),
    look("burn", plain).fx("burn"),
    look("melt", upright).fx("melt"),
    shape("flip-wall", sideways).mesh("flip-wall", |_| (36, 144)),
    shape("cube", softly).mesh("cube-turn", |_| (6, 2)),
    shape("roll-up", softly_upright).mesh("roll-up", |_| (4_800, 1)),
    cut("vortex"),
    look("glitch", plain).fx("glitch"),
    look("curtain", plain).fx("curtain"),
    cut("honeycomb"),
    look("clouds", plain).fx("clouds"),
    cut("sun-flash").fx("sun-flare"),
    look("strips", plain).fx("strips"),
    cut("spin"),
    look("coarse", plain).fx("mosaic"),
    look("film-reel", upright).fx("film-roll"),
    shape("doors", soft_plain).mesh("doors", |_| (6, 2)),
    look("tides", upright).fx("tides"),
    look("kaleidoscope", plain).fx("kaleidoscope"),
    cut("brush"),
    cut("squeeze"),
];

pub(super) fn plain(n: &Now) -> State {
    State {
        p: n.c.through(),
        deep: 0.07,
        ..State::default()
    }
}

// The direction is a mirror: the second choice is the other side, the fourth is upside down.
pub(super) fn sideways(n: &Now) -> State {
    let way = n.o.pick("way");
    let flip = [f32::from(u8::from(way == 1)), f32::from(u8::from(way == 3))];
    State { flip, ..plain(n) }
}

fn upright(n: &Now) -> State {
    let flip = [0.0, n.o.pick("way") as f32];
    State { flip, ..plain(n) }
}

fn eased(s: State) -> State {
    State { p: soft(s.p), ..s }
}

fn soft_plain(n: &Now) -> State {
    eased(plain(n))
}

fn softly(n: &Now) -> State {
    eased(sideways(n))
}

fn softly_upright(n: &Now) -> State {
    eased(upright(n))
}

fn whip(n: &Now) -> State {
    let f = |x: f32| {
        let y = clamp01(x);
        if y < 0.5 {
            16.0 * y.powi(5)
        } else {
            1.0 - (2.0 - 2.0 * y).powi(5) / 2.0
        }
    };
    let s = sideways(n);
    State {
        a: f(s.p),
        b: (f(s.p + 0.03) - f(s.p - 0.03)) * 0.85,
        ..s
    }
}

fn fly_through(n: &Now) -> State {
    State {
        rect: [0.5, 0.5, 0.0, 0.0],
        on_picture: true,
        ..plain(n)
    }
}

fn portal(n: &Now) -> State {
    let s = plain(n);
    let p = s.p;
    let ring = mix(0.18, 0.44, n.o.amount("size"));
    let wide = ring * over(clamp01(p / 0.32), 1.2) * smooth(p, 0.0, 0.1)
        + 1.15 * clamp01((p - 0.62) / 0.38).powf(2.4);
    let on = smooth(p, 0.0, 0.12) * (1.0 - smooth(p, 0.86, 1.0));
    State {
        rect: [0.5, 0.5, wide, on],
        on_picture: true,
        ..s
    }
}
