use super::eyes::{Ask, Eyes, Program};
use super::fetch::{self, Pack, FINDING};
use super::file;
use super::find::{self, Glimpse, How};
use super::watch::{Beside, Watch};
use crate::edit::object::Object;
use crate::session::paths::{takes_dir, ProjectPaths};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

// INVARIANT: everything fetched lies in a folder of this name, so that removing it never touches anything else.
const FOLDER: &str = "TCursor finding";
const WAIT: Duration = Duration::from_millis(300);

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

    fn eyes(&self, ask: Ask) -> Result<Box<dyn Eyes>, String> {
        if !self.has_models() {
            return Err(format!(
                "Finding this needs the models, and they are not on this computer yet ({}). They can be fetched on the page of any effect, under On. A box works without them.",
                fetch::size(fetch::whole(self.pack))
            ));
        }
        Ok(Box::new((self.start)(&self.models, &ask)?))
    }

    // INVARIANT: one at a time on this computer. The window and the program that an AI talks to are two programs, so
    // the lock is a file, and the system opens it again when its program ends.
    fn alone(&self, w: &Watch) -> Result<File, String> {
        let kept = |e: std::io::Error| format!("The folder of TCursor cannot be written: {e}");
        let place = self.models.parent().unwrap_or(&self.models);
        std::fs::create_dir_all(place).map_err(kept)?;
        let lock = File::create(place.join("finding.lock")).map_err(kept)?;
        loop {
            match lock.try_lock() {
                Ok(()) => return Ok(lock),
                Err(TryLockError::WouldBlock) => {
                    w.say("Waiting for another one", 0.0);
                    w.check()?;
                    std::thread::sleep(WAIT);
                }
                Err(TryLockError::Error(e)) => return Err(kept(e)),
            }
        }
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
    find::find(paths, o, w, |ask| b.eyes(ask)).map(drop)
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
    find::glimpse(paths, o, How { plain, corners }, w, |ask| b.eyes(ask))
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
