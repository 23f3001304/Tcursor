use crate::sound::music::plan::Part;
use serde::{Deserialize, Serialize};

pub const MUSIC: &str = "music";
pub const DEFAULT_STRENGTH: f32 = 0.6;

fn one() -> f32 {
    1.0
}
fn is_one(v: &f32) -> bool {
    *v == 1.0
}
fn is_none(v: &f32) -> bool {
    *v == 0.0
}
fn nothing(v: &u32) -> bool {
    *v == 0
}
fn no(v: &bool) -> bool {
    !*v
}
fn usual() -> f32 {
    DEFAULT_STRENGTH
}
fn is_usual(v: &f32) -> bool {
    *v == DEFAULT_STRENGTH
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PartAt {
    pub at_ms: u32,
    pub part: Part,
}

// A piece that is written for the film. What is missing is chosen by the style. The parts and the hits are
// moments of the recording, like everything else in a project, so they stay with what they belong to.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Music {
    pub style: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    // How much goes on, from 0 to 1, evenly over the length of the piece.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub energy: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartAt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hits: Vec<u32>,
}

// One sound of the film: an effect from the list, or music. `gain` is 1 for as loud as it was made.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SoundItem {
    pub id: String,
    pub start_ms: u32,
    pub end_ms: u32,
    pub kind: String,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub gain: f32,
    #[serde(default, skip_serializing_if = "nothing")]
    pub fade_in_ms: u32,
    #[serde(default, skip_serializing_if = "nothing")]
    pub fade_out_ms: u32,
    #[serde(default, skip_serializing_if = "no")]
    pub muted: bool,
    // Half tones higher or lower. Only for effects, like `strength`.
    #[serde(default, skip_serializing_if = "is_none")]
    pub pitch: f32,
    #[serde(default = "usual", skip_serializing_if = "is_usual")]
    pub strength: f32,
    // Which of its many ways to sound this one is.
    #[serde(default, skip_serializing_if = "nothing")]
    pub take: u32,
    // From the first to the last picture of the film, however long it gets.
    #[serde(default, skip_serializing_if = "no")]
    pub whole: bool,
    #[serde(default)]
    pub layer: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<Box<Music>>,
}

impl SoundItem {
    pub fn new(id: String, kind: String, start_ms: u32, end_ms: u32) -> Self {
        Self {
            id,
            start_ms,
            end_ms,
            kind,
            gain: 1.0,
            fade_in_ms: 0,
            fade_out_ms: 0,
            muted: false,
            pitch: 0.0,
            strength: DEFAULT_STRENGTH,
            take: 0,
            whole: false,
            layer: 0,
            music: None,
        }
    }

    pub fn is_music(&self) -> bool {
        self.kind == MUSIC
    }
}

#[cfg(test)]
#[path = "sound_tests.rs"]
mod tests;
