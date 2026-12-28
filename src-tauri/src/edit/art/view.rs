use super::usual;
use super::when::When;
use crate::edit::words::motion::Ease;
use serde::{Deserialize, Serialize};

// How the camera gets to a stop. By itself it takes the straight way to what is near and rises over what lies
// between when it is far away.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    #[default]
    Auto,
    Straight,
    Arc,
}

// A stop of the camera that looks at the sheet. It sets off at `at` and is there `secs` later; without `secs` it
// cuts. It looks at a part (`to`), at a box of the sheet (`on`), or at all of it, with `room` on each side as a share
// of the picture. A part that moves is followed. The first stop is where the camera is from the start.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Stop {
    pub at: When,
    pub secs: f32,
    #[serde(skip_serializing_if = "usual")]
    pub to: String,
    #[serde(skip_serializing_if = "usual")]
    pub on: Option<[f32; 4]>,
    #[serde(skip_serializing_if = "usual")]
    pub room: Option<f32>,
    // How the sheet leans in front of it, in degrees, as for a part.
    #[serde(skip_serializing_if = "usual")]
    pub turn: f32,
    #[serde(skip_serializing_if = "usual")]
    pub tip: f32,
    #[serde(skip_serializing_if = "usual")]
    pub flip: f32,
    #[serde(skip_serializing_if = "usual")]
    pub ease: Option<Ease>,
    #[serde(skip_serializing_if = "usual")]
    pub way: Way,
    // How much closer it still gets every second from when it sets off, as a share.
    #[serde(skip_serializing_if = "usual")]
    pub drift: f32,
}

impl Default for Stop {
    fn default() -> Self {
        Stop {
            at: When::default(),
            secs: 0.9,
            to: String::new(),
            on: None,
            room: None,
            turn: 0.0,
            tip: 0.0,
            flip: 0.0,
            ease: None,
            way: Way::Auto,
            drift: 0.0,
        }
    }
}

pub const MAX_STOPS: usize = 60;
const LEAN: f32 = 80.0;

// In the order in which they come.
pub fn tidy(all: &mut Vec<Stop>) {
    all.truncate(MAX_STOPS);
    let within = |v: f32, lo: f32, hi: f32| {
        if v.is_finite() {
            v.clamp(lo, hi)
        } else {
            lo.max(0.0)
        }
    };
    for s in all.iter_mut() {
        s.at.tidy(0.0, 600.0);
        s.secs = within(s.secs, 0.0, 60.0);
        s.room = s.room.map(|v| within(v, -0.4, 0.45));
        s.turn = within(s.turn, -720.0, 720.0);
        s.tip = within(s.tip, -LEAN, LEAN);
        s.flip = within(s.flip, -LEAN, LEAN);
        s.drift = within(s.drift, -0.5, 0.5);
        s.on =
            s.on.filter(|b| b.iter().all(|v| v.is_finite()) && b[2] > 0.0 && b[3] > 0.0);
    }
    all.sort_by(|a, b| a.at.secs.total_cmp(&b.at.secs));
}
