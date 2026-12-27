use crate::shelf::solid::{figure, portrait, save};
use crate::shelf::{Asset, Kind, MODEL, PICTURE, THUMB};
use std::cell::RefCell;
use std::path::Path;

const LARGE: usize = 900;
const SMALL: usize = 320;
const MOST_NAMES: usize = 400;

// A 3D file with everything it needs beside it. What it names is copied, so it stays whole when the user moves
// their own files. INVARIANT: only names that the reader let through get here, and none of them leads out of the
// folder.
pub fn solid(dir: &Path, src: &Path, bytes: &[u8], a: &mut Asset) -> Result<(), String> {
    let to = dir.join(MODEL);
    let beside = src.parent().unwrap_or(Path::new("."));
    let taken: RefCell<Vec<(String, Vec<u8>)>> = RefCell::default();
    let more = |name: &str| {
        let bytes = std::fs::read(beside.join(name)).ok()?;
        taken.borrow_mut().push((name.to_string(), bytes.clone()));
        Some(bytes)
    };
    let f = figure(bytes, &a.from, &more)?;
    let ext = src.extension().map(|e| e.to_string_lossy().to_lowercase());
    let main = to.join(format!("{MODEL}.{}", ext.unwrap_or("glb".into())));
    let write = |to: &Path, bytes: &[u8]| {
        let made = to.parent().map_or(Ok(()), std::fs::create_dir_all);
        made.and_then(|()| std::fs::write(to, bytes))
            .map_err(|e| e.to_string())
    };
    write(&main, bytes)?;
    for (name, bytes) in taken.into_inner() {
        write(&to.join(name), &bytes)?;
    }
    a.kind = Kind::Model;
    a.size = f.size.map(|v| (v * 1000.0).round());
    let mut names: Vec<String> = Vec::new();
    for p in &f.model.parts {
        if !p.name.is_empty() && !names.contains(&p.name) && names.len() < MOST_NAMES {
            names.push(p.name.clone());
        }
    }
    a.parts = names;
    a.moves = f.model.clips.iter().map(|c| c.name.clone()).collect();
    save(&portrait(&f, LARGE), &dir.join(PICTURE))?;
    save(&portrait(&f, SMALL), &dir.join(THUMB))
}
