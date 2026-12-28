use super::when::When;
use crate::edit::words::motion::Ease;
use crate::export::looks::core::formula::Formula;
use serde::{Deserialize, Serialize};

// What a formula of a drawing can use. `t` is the time since the start in seconds, `left` until the end, `len`
// all of it; `p` is how far the part has come in, and `grow` how far its numbers have
// counted. In copies `i` is the number of this one from 0, `n` how
// many there are, `r` a chance number of its own, `j` the number in the copies around these; `v` is the value of
// its row, `v2` and `v3` its next columns, `most` the largest value, `sum` all of them together.
pub const NAMES: &[&str; 14] = &[
    "t", "left", "len", "p", "grow", "i", "n", "r", "j", "v", "v2", "v3", "most", "sum",
];

// The same along something: `u` goes from 0 at the start of a line to 1 at its end, and from the first letter of a
// text to its last one.
pub const ALONG: &[&str; 15] = &[
    "t", "left", "len", "p", "grow", "i", "n", "r", "j", "v", "v2", "v3", "most", "sum", "u",
];

// How many numbers of its own a drawing can name, and how many of them can build on one another in a row.
pub const MAX_BEATS: usize = 16;
pub const BEATS_DEEP: usize = 5;

pub const MAX_KEYS: usize = 24;
pub const FAR: f32 = 100_000.0;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
enum Raw {
    Eased(When, f32, Ease),
    Plain(When, f32),
}

// A value at a time. The way to it takes the shape of `ease`. A time below zero counts from the end.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(from = "Raw", into = "Raw")]
pub struct Key {
    pub at: When,
    pub to: f32,
    pub ease: Ease,
}

impl From<Raw> for Key {
    fn from(r: Raw) -> Key {
        match r {
            Raw::Eased(at, to, ease) => Key { at, to, ease },
            Raw::Plain(at, to) => Key {
                at,
                to,
                ease: Ease::Smooth,
            },
        }
    }
}

impl From<Key> for Raw {
    fn from(k: Key) -> Raw {
        match k.ease {
            Ease::Smooth => Raw::Plain(k.at, k.to),
            ease => Raw::Eased(k.at, k.to, ease),
        }
    }
}

// A number of a drawing: fixed, worked out for every moment, or led from one value to the next.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Num {
    Is(f32),
    Says(String),
    Keys(Vec<Key>),
}

impl From<f32> for Num {
    fn from(v: f32) -> Num {
        Num::Is(v)
    }
}

impl Num {
    pub fn check(&self, names: &[&str]) -> Result<(), String> {
        match self {
            Num::Is(v) if !v.is_finite() => Err("it is not a number".into()),
            Num::Is(_) => Ok(()),
            Num::Says(f) => Formula::drawing(f, names).map(|_| ()),
            Num::Keys(k) if k.is_empty() => Err("it has no values".into()),
            Num::Keys(k) if k.len() > MAX_KEYS => {
                Err(format!("it has more than {MAX_KEYS} values"))
            }
            Num::Keys(k)
                if k.iter()
                    .any(|k| !k.at.secs.is_finite() || !k.to.is_finite()) =>
            {
                Err("it is not a number".into())
            }
            Num::Keys(_) => Ok(()),
        }
    }

    pub fn tidy(&mut self, lo: f32, hi: f32) {
        match self {
            Num::Is(v) => *v = v.clamp(lo, hi),
            Num::Says(_) => {}
            Num::Keys(keys) => keys.iter_mut().for_each(|k| k.to = k.to.clamp(lo, hi)),
        }
    }

    // The value when it never changes.
    pub fn fixed(&self) -> Option<f32> {
        match self {
            Num::Is(v) => Some(*v),
            _ => None,
        }
    }
}
