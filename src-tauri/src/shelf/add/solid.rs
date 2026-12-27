use super::number;
use crate::shelf::solid::{figure, portrait, save};
use crate::shelf::{Asset, Figure, Kind, MODEL, PICTURE, THUMB};
use std::cell::RefCell;
use std::path::Path;

const LARGE: usize = 900;
const SMALL: usize = 320;
const MOST_NAMES: usize = 400;

// A 3D file as it was read, with everything it needs beside it.
pub struct Whole {
    figure: Figure,
    beside: Vec<(String, Vec<u8>)>,
}

impl Whole {
    pub fn read(src: &Path, bytes: &[u8]) -> Result<Whole, String> {
        let folder = src.parent().unwrap_or(Path::new("."));
        let name = src.file_name().unwrap_or_default().to_string_lossy();
        let taken: RefCell<Vec<(String, Vec<u8>)>> = RefCell::default();
        let more = |name: &str| {
            // Whoever drops the files loses the folders they were in.
            let near = || Path::new(name).file_name().map(|n| folder.join(n));
            let bytes = std::fs::read(folder.join(name)).ok();
            let bytes = bytes.or_else(|| std::fs::read(near()?).ok())?;
            taken.borrow_mut().push((name.to_string(), bytes.clone()));
            Some(bytes)
        };
        let figure = figure(bytes, &name, &more)?;
        Ok(Whole {
            figure,
            beside: taken.into_inner(),
        })
    }

    // The names of what lies beside it, without folders.
    pub fn names(&self) -> Vec<String> {
        let last = |n: &str| Path::new(n).file_name().map(|n| n.to_string_lossy().into());
        self.beside.iter().filter_map(|(n, _)| last(n)).collect()
    }

    // The number of all files together, so that the same body in a new colour is another asset.
    pub fn number(&self, own: u32) -> u32 {
        self.beside.iter().fold(own, |n, (_, bytes)| {
            number(&[n.to_le_bytes(), number(bytes).to_le_bytes()].concat())
        })
    }
}

// Puts it in its folder. What it names is copied, so it stays whole when the user moves their own files.
// INVARIANT: only names that the reader let through get here, and none of them leads out of the folder.
pub fn solid(
    dir: &Path,
    src: &Path,
    bytes: &[u8],
    whole: Whole,
    a: &mut Asset,
) -> Result<(), String> {
    let to = dir.join(MODEL);
    let f = whole.figure;
    let ext = src.extension().map(|e| e.to_string_lossy().to_lowercase());
    let main = to.join(format!("{MODEL}.{}", ext.unwrap_or("glb".into())));
    let write = |to: &Path, bytes: &[u8]| {
        let made = to.parent().map_or(Ok(()), std::fs::create_dir_all);
        made.and_then(|()| std::fs::write(to, bytes))
            .map_err(|e| e.to_string())
    };
    write(&main, bytes)?;
    for (name, bytes) in whole.beside {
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
