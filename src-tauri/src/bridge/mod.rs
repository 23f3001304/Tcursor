// Programs that understand scripts. TCursor writes a script for them, lets them run it unseen, and brings what
// came out to the shelf.
mod after_effects;
mod blender;
mod bring;
mod run;
mod sieve;

pub use run::{run, Made};
pub use sieve::allowed;

use std::path::{Path, PathBuf};
use std::process::Command;

// What sets one program apart from another. Everything else is the same for all of them.
pub trait Bridge: Sync {
    fn key(&self) -> &'static str;

    fn name(&self) -> &'static str;

    // Where the program is on this computer.
    fn find(&self) -> Option<PathBuf>;

    // Why it cannot be used right now.
    fn busy(&self) -> Option<String> {
        None
    }

    // The ending of its scripts.
    fn ending(&self) -> &'static str;

    // The script of ours that runs the other one.
    fn frame(&self) -> &'static str;

    // Files that lie beside the script, for it to use: what we know better than whoever writes it.
    fn kit(&self) -> &'static [(&'static str, &'static [u8])] {
        &[]
    }

    // Words that lead out of the program, with commas between them: other programs, the internet, settings.
    fn refused(&self) -> &'static str;

    // What is started, one after the other. The first one runs the frame.
    fn orders(&self, program: &Path, folder: &Path) -> Vec<Command>;
}

pub static BRIDGES: [&dyn Bridge; 2] = [&blender::Blender, &after_effects::AfterEffects];

pub fn bridge(key: &str) -> Option<&'static dyn Bridge> {
    BRIDGES.iter().copied().find(|b| b.key() == key)
}

#[cfg(test)]
#[path = "bridge_tests.rs"]
mod tests;
