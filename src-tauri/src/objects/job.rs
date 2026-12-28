use super::eyes::{Ask, Eyes, Program, Told};
use super::fetch::{self, Pack, FINDING};
use super::file;
use super::find::{self, Glimpse, How};
use super::watch::{Beside, Watch};
use crate::card::turn::{hold, seeing, With};
use crate::edit::object::Object;
use crate::session::paths::{takes_dir, ProjectPaths};
use std::fs::File;
use std::path::{Path, PathBuf};

// INVARIANT: everything fetched lies in a folder of this name, so that removing it never touches anything else.
const FOLDER: &str = "TCursor finding";
const IN_USE: &str =
    "TCursor is looking for something right now. Wait until it is done, and remove them then.";

// The program that finds shapes, for as long as it has its turn on the card. INVARIANT: the turn ends after it.
struct InTurn {
    program: Program,
    _turn: File,
}

impl Eyes for InTurn {
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        self.program.look(rgb, first)
    }
}

fn waits<'a>(w: &'a Watch, line: &'a str) -> impl FnMut() -> Result<(), String> + 'a {
    move || {
        w.say(line, 0.0);
        w.check()
    }
}

// Where things lie, and how the program that finds them is started. Tests have their own.
#[derive(Clone, Debug)]
pub struct Bench {
    pub models: PathBuf,
    pub takes: PathBuf,
    pub pack: &'static Pack,
    pub start: fn(&Path, &Ask) -> Result<Program, String>,
}

impl Bench {
    pub fn of_user() -> Bench {
        let own = crate::settings::store::config_path();
        Bench {
            models: own.parent().unwrap_or(&own).join(FOLDER),
            takes: takes_dir(),
            pack: &FINDING,
            start: Program::own,
        }
    }

    pub fn has_models(&self) -> bool {
        fetch::missing(&self.models, self.pack) == 0
    }

    // Where the locks lie, beside the folder of the models.
    fn beside_models(&self) -> &Path {
        self.models.parent().unwrap_or(&self.models)
    }

    fn eyes(&self, ask: Ask, w: &Watch) -> Result<Box<dyn Eyes>, String> {
        if !self.has_models() {
            return Err(format!(
                "Finding this needs the models, and they are not on this computer yet ({}). They can be fetched on the page of any effect, under On. A box works without them.",
                fetch::size(fetch::whole(self.pack))
            ));
        }
        let wait = &mut waits(w, "Waiting until the demo is filmed");
        let turn = seeing(self.beside_models(), With::Others, wait)?;
        Ok(Box::new(InTurn {
            program: (self.start)(&self.models, &ask)?,
            _turn: turn,
        }))
    }

    // INVARIANT: one at a time on this computer.
    fn alone(&self, w: &Watch) -> Result<File, String> {
        let lock = self.beside_models().join("finding.lock");
        let wait = &mut waits(w, "Waiting for another one");
        hold(&lock, With::Nobody, wait)
    }

    // Takes away everything that was fetched, also what is only half there.
    pub fn remove_models(&self) -> Result<(), String> {
        let busy = &mut || Err(IN_USE.to_string());
        let _turn = seeing(self.beside_models(), With::Nobody, busy)?;
        if !self.models.exists() {
            return Ok(());
        }
        let gone = std::fs::remove_dir_all(&self.models);
        gone.map_err(|e| format!("{} could not be removed: {e}", self.models.display()))
    }

    fn beside(&self, w: &Watch) -> Result<Beside, String> {
        let beside = w.beside(self.takes.clone());
        w.check()?;
        Ok(beside)
    }
}

// The objects whose shape was not found yet. A box that nobody has placed, or a thing nobody has pointed at, is not
// one of them.
pub fn missing(paths: &ProjectPaths, all: &[Object]) -> Vec<Object> {
    // Nothing is for an object yet that is only there for a moment.
    let used = |o: &Object| o.start_ms < o.end_ms;
    let open = |o: &&Object| o.told() && used(o) && !file(paths, o).exists();
    all.iter().filter(open).cloned().collect()
}

// Finds the shape of an object through its whole time and keeps it.
pub fn find(b: &Bench, paths: &ProjectPaths, o: &Object, w: &Watch) -> Result<(), String> {
    let _own = b.alone(w)?;
    let _beside = b.beside(w)?;
    if file(paths, o).exists() {
        return Ok(());
    }
    find::find(paths, o, w, |ask| b.eyes(ask, w)).map(drop)
}

// What it looks like at the moment somebody points at it. `corners`: the exact sides of a box, and how
// round it is, shall be read off the picture.
pub fn glimpse(
    b: &Bench,
    paths: &ProjectPaths,
    o: &Object,
    corners: bool,
    w: &Watch,
) -> Result<Glimpse, String> {
    let _beside = b.beside(w)?;
    let plain = !b.has_models();
    find::glimpse(paths, o, How { plain, corners }, w, |ask| b.eyes(ask, w))
}

// Shapes that no object of the project belongs to any more.
pub fn tidy(paths: &ProjectPaths, all: &[Object]) {
    let used: Vec<PathBuf> = all.iter().map(|o| file(paths, o)).collect();
    let old = std::fs::read_dir(paths.objects())
        .into_iter()
        .flatten()
        .flatten();
    for f in old.map(|e| e.path()).filter(|p| !used.contains(p)) {
        let _ = std::fs::remove_file(f);
    }
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
