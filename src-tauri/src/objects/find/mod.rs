// Finds the shape of an object in every picture of its time, once, and keeps it.
mod drawn;
mod edge;
mod follow;
mod glimpse;
mod roll;
mod surface;
mod walk;

use super::eyes::{Ask, Eyes};
use super::film::Writer;
use super::watch::Watch;
use crate::edit::object::{Kind, Object};
use crate::session::paths::ProjectPaths;
use anyhow::{anyhow, Result};
use drawn::Drawn;
pub use edge::Mask;
use follow::Boxed;
pub use glimpse::{glimpse, Glimpse, How};
use roll::{Look, Roll};
use std::path::PathBuf;
pub use surface::Sight;
use walk::{both, Span};

// Finds an object through its whole time and keeps its shape in the project. `eyes` starts the model; a box needs
// none.
pub fn find(
    paths: &ProjectPaths,
    o: &Object,
    w: &Watch,
    eyes: impl FnOnce(Ask) -> Result<Box<dyn Eyes>, String>,
) -> Result<PathBuf, String> {
    let to = super::file(paths, o);
    let work = || -> Result<()> {
        w.say("Looking at the recording", 0.0);
        let look = match o.kind {
            Kind::Box => Look::Grey,
            _ => Look::Colour,
        };
        let roll = Roll::open(paths, o, look)?;
        let span = Span::of(o, roll.all_ms);
        let size = match o.kind {
            Kind::Box => (1, 1),
            _ => roll.size,
        };
        let mut out = Writer::new(&to, size, o.start_ms)?;
        let all = roll.size;
        let done = match (o.kind, o.rect) {
            (Kind::Box, Some(rect)) => {
                let mut by = Boxed {
                    out: &mut out,
                    size: (all.0 as i32, all.1 as i32),
                    rect,
                    follower: None,
                };
                both(&roll, &span, w, &mut by)
            }
            (Kind::Box, None) => Err(anyhow!("a box without a place")),
            _ => eyes(Ask::of(o, all))
                .map_err(|e| anyhow!(e))
                .and_then(|mut e| {
                    let size = (all.0 as usize, all.1 as usize);
                    // Each hair of a person moves on its own, and their model is fast.
                    let every = o.kind == Kind::Person;
                    let mut by = Drawn::new(e.as_mut(), &mut out, w, size, every);
                    both(&roll, &span, w, &mut by)
                }),
        };
        match done {
            Ok(()) => drop(out.done(o.end_ms)?),
            Err(e) => {
                out.drop_it();
                return Err(e);
            }
        }
        Ok(())
    };
    work().map_err(|e| w.check().err().unwrap_or_else(|| e.to_string()))?;
    w.say("Done", 1.0);
    Ok(to)
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
