pub mod check;
pub mod commands;
pub mod names;
pub mod parts;
mod patch;
pub mod recipes;
mod tidy;
mod word;

use super::words::motion::Ease;
use parts::{Of, Part, Pixels, Sheets};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::edit::look::LookValue;
pub use patch::patched;
pub use tidy::tidy;
pub use word::Word;

pub const MAX_KNOBS: usize = 8;
pub const MAX_TONES: usize = 6;
pub const MAX_PASSES: usize = 6;

// What an effect lies on: the finished picture, the window with the pointer still on top of it, the change
// from one clip to the next, or a window that has left its place and stands in space.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum On {
    #[default]
    Picture,
    Window,
    Cut,
    Space,
}

impl On {
    pub const ALL: [On; 4] = [On::Picture, On::Window, On::Cut, On::Space];

    // INVARIANT: each of these is a look of the catalogue, whose place says when it is drawn.
    pub fn look(self) -> &'static str {
        match self {
            On::Picture => "made-picture",
            On::Window => "made-window",
            On::Cut => "made-cut",
            On::Space => "made-space",
        }
    }
}

pub fn is_made(look: &str) -> bool {
    On::ALL.iter().any(|o| o.look() == look)
}

// A slider of an effect. Formulas know its value by `key`. With `names` it is a choice among them, counted from 0.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Knob {
    pub key: String,
    pub name: String,
    pub from: f32,
    pub to: f32,
    pub at: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
}

impl Default for Knob {
    fn default() -> Self {
        Knob {
            key: String::new(),
            name: String::new(),
            from: 0.0,
            to: 1.0,
            at: 0.5,
            names: Vec::new(),
        }
    }
}

impl Knob {
    // What the user set, or the value it begins with.
    pub fn value(&self, set: &BTreeMap<String, LookValue>) -> f32 {
        match set.get(&self.key) {
            Some(LookValue::Amount(v)) if v.is_finite() => v.clamp(self.from, self.to),
            _ => self.at,
        }
    }
}

// An effect that somebody wrote instead of picking it: a person, a model, or a ready-made one that was
// opened. `like` is the ready-made one it began with. It comes in within `come` seconds and leaves within
// `go`; with `fps` its own clock goes in steps, as in drawn animation. `ground` is how much of a flat ground
// under its sheets there is, and `word` a word whose letters its formulas can use. It can look `past` seconds back,
// and `flash` is a formula for its flashes, which are slowed to what is safe to look at.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Made {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub like: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub say: String,
    pub on: On,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub knobs: Vec<Knob>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tones: Vec<String>,
    pub come: f32,
    pub go: f32,
    pub ease: Ease,
    #[serde(skip_serializing_if = "not")]
    pub fps: f32,
    #[serde(skip_serializing_if = "all_of_it")]
    pub ground: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<Word>,
    #[serde(skip_serializing_if = "not")]
    pub past: f32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub flash: String,
    pub parts: Vec<Part>,
}

fn not(v: &f32) -> bool {
    *v == 0.0
}

pub(crate) fn all_of_it(v: &f32) -> bool {
    *v == 1.0
}

impl Default for Made {
    fn default() -> Self {
        Made {
            like: String::new(),
            name: "My effect".into(),
            say: String::new(),
            on: On::Picture,
            knobs: Vec::new(),
            tones: Vec::new(),
            come: 0.5,
            go: 0.5,
            ease: Ease::Smooth,
            fps: 0.0,
            ground: 1.0,
            word: None,
            past: 0.0,
            flash: String::new(),
            parts: Vec::new(),
        }
    }
}

impl Made {
    // Whether it does something with the words of a text, so that it needs one.
    pub fn on_words(&self) -> bool {
        self.parts.iter().any(|p| match p {
            Part::Pixels(p) => p.words,
            Part::Sheets(s) => s.of == Of::Words,
        })
    }

    pub fn flashes(&self) -> bool {
        !self.flash.trim().is_empty()
    }

    // Whether it needs the pictures from before this one.
    pub fn looks_back(&self) -> bool {
        self.past > 0.0 && self.parts.iter().any(Part::looks_back)
    }

    // Whether its pixels show other moments of the recording. Without chosen ones it takes some of its own.
    pub fn shows_moments(&self) -> bool {
        let still = |p: &Part| matches!(p, Part::Pixels(p) if !p.still.trim().is_empty());
        self.parts.iter().any(still)
    }

    pub fn has_sheets(&self) -> bool {
        self.parts.iter().any(|p| matches!(p, Part::Sheets(_)))
    }

    // Something small to begin with, for each thing an effect can lie on.
    pub fn simple(look: &str) -> Made {
        let on = On::ALL.into_iter().find(|o| o.look() == look);
        let on = on.unwrap_or_default();
        let text = |s: &str| s.to_string();
        let mut px = Pixels::default();
        match on {
            On::Picture => px.gain = text("1 - p * 0.5 * smoothstep(0.35, 1, length(x, y))"),
            On::Window => {
                px.glow = text("fill(abs(length(x - cx, y - cy) - ca * 0.6) - 0.004) * (1 - ca)")
            }
            On::Cut => px.smear_x = text("p * 0.5"),
            On::Space => {}
        }
        let part = match on {
            On::Space => Part::Sheets(Box::new(Sheets {
                turn_y: text("p * 18"),
                turn_x: text("p * 6"),
                ..Sheets::default()
            })),
            _ => Part::Pixels(Box::new(px)),
        };
        Made {
            on,
            parts: vec![part],
            ..Made::default()
        }
    }

    pub fn knob_keys(&self) -> Vec<&str> {
        self.knobs.iter().map(|k| k.key.as_str()).collect()
    }
}

#[cfg(test)]
#[path = "made_tests.rs"]
mod tests;
