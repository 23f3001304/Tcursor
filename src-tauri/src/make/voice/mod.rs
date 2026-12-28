pub mod commands;
pub mod ear;
mod job;
pub mod keep;
mod numbers;
pub mod ready;
pub mod speaker;
pub mod text;
pub mod times;

use super::job::Room;
use super::setup::Bench;
use super::watch::Watch;
use crate::edit::captions::CaptionWord;
use crate::edit::speech::{Say, Speech};
use crate::ports::secrets::SecretPort;
use keep::Kept;
use std::path::Path;

// Speech recognition, for a voice that does not say when it says what.
pub trait Ear {
    fn hear(&self, wav: &Path, language: &str, w: &Watch) -> Result<Vec<CaptionWord>, String>;
}

// Says something and keeps it. Sentences that were said before in the same way are taken from what is kept.
pub fn speak(
    b: &Bench,
    secrets: &dyn SecretPort,
    ear: Option<&dyn Ear>,
    of: Say,
    w: &Watch,
) -> Result<Speech, String> {
    let of = of.checked()?;
    let speaker = speaker::pick(b, secrets)?;
    let voice = speaker::voice(&speaker.voices()?, &of, &b.choice().voice)?;
    let _beside = w.beside(b.takes.clone());
    w.check()?;
    let room = Room::new()?;
    let job = job::Job {
        speaker,
        voice,
        of,
        kept: Kept(b.voices()),
        ear,
        w,
        room: room.path(),
    };
    job.run()
}
