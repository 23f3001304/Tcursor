pub mod commands;
mod ease;
pub mod finish;
pub mod ink;
pub mod marks;
pub mod motion;
pub mod own;
pub(super) mod patch;
pub mod place;
pub mod recipes;
mod tidy;

pub use patch::patched;
pub(crate) use patch::{lay, unknown};

use finish::Finish;
use ink::{Accent, Back, Face, Ink};
use marks::Mark;
use motion::{Pose, Step, Wave};
use own::{Air, Echo, Play, Warp};
use place::{Behind, Show, Spot};
use serde::{Deserialize, Serialize};

// The look whose words, letters and movement are all free. Its recipe is a `Words`.
pub const FREE_TEXT: &str = "free-text";

pub const MAX_CHARS: usize = 300;
pub const MAX_STEPS: usize = 12;
pub const MAX_WAVES: usize = 6;
pub const MAX_FINISHES: usize = 4;
pub const MAX_PLAYS: usize = 12;
pub const MAX_MARKS: usize = 8;
pub const MAX_ECHOES: u32 = 8;

pub(crate) fn usual<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

// Everything about a free text: what it says, how it looks, where it stands and how it moves. In `text`
// a new line starts a new line, words in *stars* take the accent, and {0>128} counts up.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Words {
    pub text: String,
    #[serde(skip_serializing_if = "usual")]
    pub face: Face,
    #[serde(skip_serializing_if = "usual")]
    pub ink: Ink,
    #[serde(skip_serializing_if = "usual")]
    pub accent: Accent,
    #[serde(skip_serializing_if = "usual")]
    pub back: Back,
    #[serde(skip_serializing_if = "usual")]
    pub spot: Spot,
    #[serde(skip_serializing_if = "usual")]
    pub show: Show,
    // Where every letter is before the first step.
    #[serde(skip_serializing_if = "usual")]
    pub from: Pose,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waves: Vec<Wave>,
    // Movement, bending and what is in the air, all written as formulas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub play: Vec<Play>,
    // What is drawn with the words: bubbles, carets, frames.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
    #[serde(skip_serializing_if = "usual")]
    pub warp: Warp,
    #[serde(skip_serializing_if = "usual")]
    pub air: Air,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub finish: Vec<Finish>,
    // Fading copies that follow the letters.
    #[serde(skip_serializing_if = "usual")]
    pub trail: f32,
    #[serde(skip_serializing_if = "usual")]
    pub echo: Echo,
    #[serde(skip_serializing_if = "usual")]
    pub behind: Behind,
    // The ready-made style and movement it was last given, for the name in the editor.
    #[serde(skip_serializing_if = "usual")]
    pub style: String,
    #[serde(skip_serializing_if = "usual")]
    pub motion: String,
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
