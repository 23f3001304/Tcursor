mod system;

pub use system::System;

use crate::edit::speech::Say;
use crate::make::setup::{Bench, Voices};
use crate::make::watch::Watch;
use crate::ports::secrets::SecretPort;
pub use crate::ports::voice::Spoken;
use serde::Serialize;
use std::path::Path;

// Somebody who can speak.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Voice {
    pub name: String,
    // What it is like, in a few words.
    pub about: String,
    // As in "en-US". Empty when it speaks every language.
    pub language: String,
}

pub struct Order<'a> {
    // The sentences, one after another.
    pub lines: &'a [String],
    pub voice: &'a Voice,
    pub of: &'a Say,
    // An empty folder for its files, gone afterwards.
    pub room: &'a Path,
}

// Something that speaks: the system, a program on this computer, or a service.
pub trait Speaker {
    fn name(&self) -> &'static str;
    fn voices(&self) -> Result<Vec<Voice>, String>;
    // Whether it understands in words how something is to be said.
    fn told(&self) -> bool {
        false
    }
    // Whether it speaks slower or faster by itself.
    fn paced(&self) -> bool {
        false
    }
    // One sound file for each sentence, with when each word begins if it knows that.
    fn say(&self, o: &Order, w: &Watch) -> Result<Vec<Spoken>, String>;
}

// The one the person picked. INVARIANT: when that one is not ready the answer is an error and never another
// one: a service costs money and gets to read the words.
pub fn pick(b: &Bench, _secrets: &dyn SecretPort) -> Result<Box<dyn Speaker>, String> {
    match b.choice().voices {
        Voices::Windows => Ok(Box::new(System::new())),
    }
}

fn names(all: &[Voice]) -> String {
    let all: Vec<&str> = all.iter().map(|v| v.name.as_str()).collect();
    all.join(", ")
}

// "en" of "en-US".
pub fn tongue(language: &str) -> String {
    let own = language.split(['-', '_']).next();
    own.unwrap_or_default().to_lowercase()
}

// The voice for a request: the one it names, else the one the person usually takes, else the first that
// speaks the language.
pub fn voice(all: &[Voice], of: &Say, usual: &str) -> Result<Voice, String> {
    let named = |name: &str| all.iter().find(|v| v.name.eq_ignore_ascii_case(name));
    if !of.voice.is_empty() {
        let own = named(&of.voice).cloned();
        return own.ok_or_else(|| {
            let (name, all) = (&of.voice, names(all));
            format!("The voice \"{name}\" is not here. There are {all}.")
        });
    }
    let tongue_of = tongue(&of.language);
    let speaks = |v: &&Voice| {
        of.language.is_empty() || v.language.is_empty() || tongue(&v.language) == tongue_of
    };
    let own = named(usual).filter(speaks);
    let own = own.or_else(|| all.iter().find(speaks));
    own.cloned().ok_or_else(|| match all.is_empty() {
        true => "There is no voice on this computer. Windows has some in its settings, under Time & language, Speech.".into(),
        false => format!("No voice here speaks \"{}\".", of.language),
    })
}

#[cfg(test)]
#[path = "speaker_tests.rs"]
mod tests;
