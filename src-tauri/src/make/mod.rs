mod clean;
pub mod commands;
mod engine;
pub mod fetch;
pub mod job;
pub mod mark;
mod online;
pub mod setup;
pub mod split;
mod text;
pub mod voice;
pub mod watch;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum What {
    #[default]
    Picture,
    // A 3D file. It is made from a picture, which is made first when there is none.
    Model,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    // One thing, cut out.
    #[default]
    Object,
    // Somebody, cut out, who can come again in the next picture.
    Character,
    // A place, a drawing or a mood, to its edges.
    Scene,
    // A surface that goes on without a seam.
    Texture,
    Photo,
}

impl Kind {
    pub fn alone(self) -> bool {
        matches!(self, Kind::Object | Kind::Character)
    }
}

// What somebody wants to have made.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Ask {
    pub what: What,
    // Their own words. INVARIANT: they are added to, never replaced.
    pub say: String,
    pub kind: Kind,
    // Assets it should look like, or the character who comes again.
    pub like: Vec<String>,
    // Width and height in pixels. Zero is the usual size of the kind.
    pub size: [u32; 2],
    // The same number with the same words makes the same picture again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
}

// How an asset came to be. It stays with the asset, so that another one can be made.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Made {
    pub ask: Ask,
    pub by: String,
}

pub const MOST_WORDS: usize = 600;
pub const MOST_LIKE: usize = 3;
const LEAST_SIDE: u32 = 256;
const MOST_SIDE: u32 = 2048;
const MOST_PIXELS: u32 = 2_100_000;
// The picture models work in squares of this many pixels.
const STEP: u32 = 16;

fn usual(ask: &Ask) -> [u32; 2] {
    match (ask.what, ask.kind) {
        (What::Picture, Kind::Character) => [832, 1216],
        (What::Picture, Kind::Scene | Kind::Photo) => [1536, 864],
        _ => [1024, 1024],
    }
}

fn fitted(size: [u32; 2]) -> [u32; 2] {
    let [w, h] = size.map(|v| v.clamp(LEAST_SIDE, MOST_SIDE) as f32);
    let k = (MOST_PIXELS as f32 / (w * h)).sqrt().min(1.0);
    [w, h].map(|v| ((v * k) as u32 / STEP * STEP).max(LEAST_SIDE))
}

impl Ask {
    // The request as it is worked on, or why it is not.
    pub fn checked(mut self) -> Result<Self, String> {
        self.say = self.say.split_whitespace().collect::<Vec<_>>().join(" ");
        if self.say.is_empty() {
            return Err("Say what it should show.".into());
        }
        if self.say.chars().count() > MOST_WORDS {
            return Err(format!(
                "That is too long. {MOST_WORDS} letters are the most."
            ));
        }
        if self.like.len() > MOST_LIKE {
            return Err(format!("It can look like {MOST_LIKE} assets at most."));
        }
        text::refuse::check(&self.say)?;
        self.size = match self.size.contains(&0) {
            true => usual(&self),
            false => fitted(self.size),
        };
        Ok(self)
    }

    // A name for the shelf: the first few words.
    pub fn name(&self) -> String {
        let mut out = String::new();
        for word in self.say.split(' ') {
            if !out.is_empty() && out.chars().count() + word.chars().count() > 36 {
                break;
            }
            out = format!("{out} {word}").trim_start().to_string();
        }
        let out = out.trim_end_matches([',', '.', ';', ':']);
        let mut all = out.chars().take(60);
        let first = all.next().map(|c| c.to_uppercase().to_string());
        first.unwrap_or_default() + &all.collect::<String>()
    }
}

#[cfg(test)]
pub mod fake;
#[cfg(test)]
#[path = "make_tests.rs"]
mod tests;
