use crate::export::looks::core::opts::Opts;
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::pen::Pen;

pub type Tell = fn(&Now) -> State;
pub type Write = fn(&mut Pen, &Now, &State);
pub type Size = fn(&Opts) -> (u32, u32);

// How one look is drawn: its story, the shader sections it uses and how many corners they need.
// `long` is how many seconds the story is written for, `mid` where its beginning and its end are, and
// `join` how long it blends with the plain picture at both ends of its block. `fit` is how much smaller
// the shape is inside another one, which has only the window to show it on.
#[derive(Clone, Copy)]
pub struct Gear {
    pub key: &'static str,
    pub tell: Tell,
    pub long: f32,
    pub mid: (f32, f32),
    pub join: f32,
    pub fx: &'static str,
    pub mesh: &'static str,
    pub size: Size,
    pub dabs: &'static str,
    pub many: fn(&Opts) -> u32,
    pub loose: bool,
    pub behind: bool,
    pub fit: f32,
    pub ink: Option<Write>,
    pub shares: Shares,
}

// What several looks of the same key share when they are on together. Each of them changes everything
// except a part of its own, and one after the other they would leave no part alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shares {
    Nothing,
    // One pass draws all of them.
    Pass,
    // The first pass changes what lies around all of the parts, and every look draws its own part.
    Rest,
}

pub const PLAIN: &str = "plain";

fn none(_: &Opts) -> (u32, u32) {
    (0, 0)
}

pub const fn look(key: &'static str, tell: Tell) -> Gear {
    Gear {
        key,
        tell,
        long: 1.0,
        mid: (0.0, 1.0),
        join: 0.06,
        fx: PLAIN,
        mesh: "",
        size: none,
        dabs: "",
        many: |_| 0,
        loose: false,
        behind: false,
        fit: 1.0,
        ink: None,
        shares: Shares::Nothing,
    }
}

impl Gear {
    pub const fn time(self, long: f32, come: f32, go: f32) -> Gear {
        let mid = (come, go);
        Gear { long, mid, ..self }
    }

    pub const fn join(self, join: f32) -> Gear {
        Gear { join, ..self }
    }

    pub const fn fx(self, fx: &'static str) -> Gear {
        Gear { fx, ..self }
    }

    pub const fn mesh(self, mesh: &'static str, size: Size) -> Gear {
        Gear { mesh, size, ..self }
    }

    pub const fn dabs(self, dabs: &'static str, many: fn(&Opts) -> u32) -> Gear {
        Gear { dabs, many, ..self }
    }

    // The window leaves its place, so what is pinned to it cannot follow.
    pub const fn loose(self) -> Gear {
        Gear {
            loose: true,
            ..self
        }
    }

    // Drawn behind the window when the window is a shape of its own.
    pub const fn behind(self) -> Gear {
        Gear {
            behind: true,
            ..self
        }
    }

    pub const fn fit(self, fit: f32) -> Gear {
        Gear { fit, ..self }
    }

    pub const fn shares(self, shares: Shares) -> Gear {
        Gear { shares, ..self }
    }

    pub const fn ink(self, write: Write) -> Gear {
        Gear {
            ink: Some(write),
            ..self
        }
    }
}
