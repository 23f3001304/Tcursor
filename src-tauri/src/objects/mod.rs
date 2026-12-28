// Objects in a recording: how their shapes are kept over time, and how they are found.
pub mod ahead;
pub mod commands;
pub mod desk;
mod engine;
pub mod eyes;
pub mod film;
pub mod find;
pub mod job;
pub mod packs;
pub mod watch;

use crate::edit::object::Object;
use crate::session::paths::ProjectPaths;
use std::path::{Path, PathBuf};

// Shapes that an older way of finding them made are made again.
const WAY: u32 = 1;

// A number that changes with everything the shape of an object depends on.
pub fn mark(o: &Object) -> u64 {
    let place = (o.of, o.kind, o.at_ms, o.rect, &o.points);
    let all = (WAY, place, o.start_ms, o.end_ms);
    let text = serde_json::to_string(&all).unwrap_or_default();
    let fnv = |h: u64, b: u8| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    text.bytes().fold(0xcbf2_9ce4_8422_2325, fnv)
}

// INVARIANT: an object that was changed has another file. So a shape never belongs to an older version of it, and
// going back one step finds the old one again.
pub fn file(paths: &ProjectPaths, o: &Object) -> PathBuf {
    let name = format!("{}-{:016x}.shape", o.id, mark(o));
    paths.objects().join(name)
}

// The program that looks at the pictures: `tcursor finder <folder of the models>`.
pub fn serve_stdio() {
    let Some(folder) = std::env::args_os().nth(2).map(PathBuf::from) else {
        return;
    };
    answer(&folder);
}

// INVARIANT: nobody else writes to the output. ONNX Runtime prints lines of its own.
fn answer(models: &Path) {
    if let Ok((from, to)) = crate::platform::own_stdio() {
        let _ = eyes::serve::serve(from, to, |ask| engine::open(models, ask));
    }
}

#[cfg(test)]
pub mod fake;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
