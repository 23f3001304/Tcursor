pub(super) mod run;
mod sd;
mod trellis;
mod vision;

use super::setup::{Bench, Models, Pictures};
use super::watch::Watch;
use super::{online, packs, What};
use crate::packs::Pack;
use crate::ports::secrets::SecretPort;
use std::path::Path;
pub use vision::Vision;

// What an engine is asked for.
pub struct Order<'a> {
    pub text: &'a str,
    pub size: [u32; 2],
    pub seed: u32,
    // PNG files it should look like. For a 3D model there is one: what it is made from.
    pub like: &'a [Vec<u8>],
    // Leave the ground out, if it can.
    pub clear: bool,
    // The edges have to go on at the other side.
    pub tile: bool,
    // An empty folder for its files, gone afterwards.
    pub room: &'a Path,
}

// Something that makes pictures or 3D models: a program on this computer, or a service.
pub trait Engine {
    fn name(&self) -> &'static str;
    // Whether it can leave the ground of a picture out by itself.
    fn clears(&self) -> bool {
        false
    }
    // Whether the same number gives the same thing again.
    fn seeded(&self) -> bool {
        true
    }
    // The bytes of a PNG or a GLB.
    fn make(&self, o: &Order, w: &Watch) -> Result<Vec<u8>, String>;
}

const NOT_YET: &str =
    "Making pictures is not set up yet. It is in Settings, under Pictures and voices.";
const NO_MODELS: &str =
    "Making 3D models is not switched on. It is in Settings, under Pictures and voices.";

pub(super) fn key(
    secrets: &dyn SecretPort,
    of: online::Which,
) -> Result<crate::ports::secrets::Secret, String> {
    let missing = || {
        format!(
            "The key for {} is missing. It goes into Settings, under Pictures and voices.",
            of.name()
        )
    };
    secrets.get(of.key()).ok_or_else(missing)
}

// The engine the person picked. INVARIANT: when that one is not ready the answer is an error and never
// another engine: a service costs money and gets to read the words.
pub fn pick(b: &Bench, secrets: &dyn SecretPort, what: What) -> Result<Box<dyn Engine>, String> {
    let (choice, folder) = (b.choice(), b.folder());
    let there = |pack: &Pack, e: Option<Box<dyn Engine>>| match b.has(pack) {
        true => e.ok_or(NOT_YET.to_string()),
        false => Err(NOT_YET.into()),
    };
    match what {
        What::Picture => match choice.pictures {
            Pictures::Here => there(&packs::PICTURES, sd::Sd::new(&folder)),
            Pictures::Google => Ok(Box::new(online::Google::new(key(
                secrets,
                online::Which::Google,
            )?))),
            Pictures::Openai => Ok(Box::new(online::Openai::new(key(
                secrets,
                online::Which::Openai,
            )?))),
        },
        What::Model => match choice.models {
            Models::Off => Err(NO_MODELS.into()),
            Models::Here => there(&packs::MODELS, trellis::Trellis::new(&folder)),
            Models::Tripo => Ok(Box::new(online::Tripo::new(key(
                secrets,
                online::Which::Tripo,
            )?))),
        },
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
