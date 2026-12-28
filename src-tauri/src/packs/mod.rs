pub mod commands;
mod desk;
mod fetch;
mod moving;
mod place;
mod told;
mod unzip;

use crate::shoot::eyes::pack as eyes;
use crate::{asr::models as captions, make::packs as making, objects::packs as finding};
pub use fetch::{get, missing, program, size, there, whole, within};
pub use place::{folder, Place};

// One file from the internet. INVARIANT: size and hash are of one fixed version, so that nothing else can ever get
// onto the computer.
#[derive(Debug)]
pub struct File {
    pub url: &'static str,
    // Its place in the folder: a file, or for a zip the folder it is unpacked into.
    pub to: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    // For a zip: the program or library in it that is needed. A virus scanner may take it away again.
    pub holds: &'static str,
}

impl File {
    pub fn zip(&self) -> bool {
        !self.holds.is_empty()
    }
}

// Everything one thing that TCursor can do needs on this computer. INVARIANT: all of them are optional.
#[derive(Debug)]
pub struct Pack {
    pub key: &'static str,
    pub files: &'static [File],
    // Those without which it is of no use. They are fetched with it.
    pub needs: &'static [&'static Pack],
}

// In the order of the page that shows them.
pub static ALL: [&Pack; 11] = [
    &finding::FINDING,
    &captions::TINY_EN,
    &captions::BASE_EN,
    &captions::SMALL_EN,
    &captions::BASE,
    &making::PICTURES,
    &making::VOICES,
    &making::EXPRESSIVE,
    &making::MODELS,
    &eyes::SMALL,
    &eyes::LARGE,
];

#[cfg(test)]
mod fake;
#[cfg(test)]
#[path = "packs_tests.rs"]
mod tests;
