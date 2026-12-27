use super::look::{dir, drawing};
use super::roots::within;
use super::ABOUT;
use crate::edit::art::Art;
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for one in std::fs::read_dir(from)? {
        let one = one?;
        let (own, to) = (one.path(), to.join(one.file_name()));
        if own.is_dir() {
            copy(&own, &to)?;
        } else if one.file_name() != ABOUT {
            std::fs::copy(&own, &to)?;
        }
    }
    // Last, because an asset is there as soon as this file is.
    let about = from.join(ABOUT);
    if about.is_file() {
        std::fs::copy(about, to.join(ABOUT))?;
    }
    Ok(())
}

// Everything a drawing uses, and what the drawings in it use.
pub(super) fn used<'a>(arts: impl Iterator<Item = &'a Art>) -> BTreeSet<String> {
    fn into(art: &Art, out: &mut BTreeSet<String>) {
        for id in art.assets() {
            if out.insert(id.to_string()) {
                if let Some(inner) = drawing(id) {
                    into(&inner, out);
                }
            }
        }
    }
    let mut out = BTreeSet::new();
    arts.for_each(|a| into(a, &mut out));
    out
}

// Puts a copy of what these drawings use into the project, so that it can be moved, kept and sent as one.
pub fn bring<'a>(project: &Path, arts: impl Iterator<Item = &'a Art>) {
    for id in used(arts) {
        let to = within(project).join(&id);
        if to.join(ABOUT).is_file() {
            continue;
        }
        let Some(from) = dir(&id) else { continue };
        if let Err(e) = copy(&from, &to) {
            eprintln!("[SHELF] {id} was not copied into the project: {e}");
        }
    }
}
