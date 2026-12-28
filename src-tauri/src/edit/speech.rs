use super::captions::CaptionWord;
use serde::{Deserialize, Serialize};

pub const SPEECH: &str = "speech";
pub const MOST_LETTERS: usize = 3_000;
const MOST_HOW: usize = 200;
// How much slower and faster than by itself a voice can speak and still sound like somebody.
pub const PACE: (f32, f32) = (0.6, 1.6);

fn one() -> f32 {
    1.0
}
fn is_one(v: &f32) -> bool {
    *v == 1.0
}

// What somebody wants to hear said. What is missing is as usual for the voice.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Say {
    pub say: String,
    // The name of a voice. Empty is the one the person picked.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub voice: String,
    // In ordinary words, such as "calm and close". Not every voice understands them.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub how: String,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub pace: f32,
    // As in "en" or "de-AT". Empty is the language of the voice.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
}

impl Default for Say {
    fn default() -> Self {
        Self {
            say: String::new(),
            voice: String::new(),
            how: String::new(),
            pace: 1.0,
            language: String::new(),
        }
    }
}

fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Say {
    // The request as it is worked on, or why it is not.
    pub fn checked(self) -> Result<Self, String> {
        let of = Self {
            say: plain(&self.say),
            voice: plain(&self.voice),
            how: plain(&self.how),
            pace: match self.pace.is_finite() {
                true => self.pace.clamp(PACE.0, PACE.1),
                false => 1.0,
            },
            language: self.language.trim().into(),
        };
        if !of.say.chars().any(char::is_alphanumeric) {
            return Err("Write what is to be said.".into());
        }
        if of.say.chars().count() > MOST_LETTERS {
            return Err(format!(
                "That is too long for one piece. {MOST_LETTERS} letters are the most. Say it in several."
            ));
        }
        if of.how.chars().count() > MOST_HOW {
            return Err("Say in a few words how it is to be said.".into());
        }
        Ok(of)
    }
}

// Something that was said for the film: the request, the file in the project it lies in, and when each word is
// heard in that file.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Speech {
    #[serde(flatten)]
    pub of: Say,
    pub file: String,
    // How long the file is.
    pub ms: u32,
    // The part of the file that is heard, when its beginning or its end was cut off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<[u32; 2]>,
    pub words: Vec<CaptionWord>,
    // The voice did not say when it says them, so they were worked out from the sound.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub guessed: bool,
}

// INVARIANT: the file is one plain name in the project, whatever a project from somewhere else says.
pub fn plain_file(name: &str) -> bool {
    let fine = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let own = name.strip_suffix(".wav").unwrap_or_default();
    (1..=64).contains(&own.len()) && own.chars().all(fine)
}

impl Speech {
    pub fn heard(&self) -> [u32; 2] {
        self.part.unwrap_or([0, self.ms])
    }

    pub fn long_ms(&self) -> u32 {
        let [from, to] = self.heard();
        to.saturating_sub(from)
    }

    pub fn text(&self) -> String {
        let all: Vec<String> = self.said().map(|w| w.text).collect();
        all.join(" ")
    }

    // The words that are heard, counted from where the sound begins.
    pub fn said(&self) -> impl Iterator<Item = CaptionWord> + '_ {
        let [from, to] = self.heard();
        let inside = move |w: &&CaptionWord| w.start_ms >= from && w.start_ms < to;
        self.words.iter().filter(inside).map(move |w| CaptionWord {
            start_ms: w.start_ms - from,
            end_ms: w.end_ms.min(to) - from,
            text: w.text.clone(),
        })
    }
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;

    // Something that was said: a word every 500 ms, each 400 ms long.
    pub fn said(text: &str) -> Speech {
        let words = text.split_whitespace().zip(0..);
        let words: Vec<CaptionWord> = words
            .map(|(w, i)| CaptionWord {
                start_ms: i * 500,
                end_ms: i * 500 + 400,
                text: w.into(),
            })
            .collect();
        Speech {
            of: Say {
                say: text.into(),
                ..Say::default()
            },
            file: "voice_test.wav".into(),
            ms: words.len() as u32 * 500,
            part: None,
            words,
            guessed: false,
        }
    }
}

#[cfg(test)]
#[path = "speech_tests.rs"]
mod tests;
