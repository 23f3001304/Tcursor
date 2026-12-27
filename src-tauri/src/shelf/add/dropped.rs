use super::{added, MOVING, SOLID, STILL};
use crate::shelf::Asset;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const MOST_FILES: usize = 64;

// Files that are dropped onto the window come as bytes, one after the other. They wait in a folder of their own
// until all of them are there, because a model needs what lies beside it.
pub fn room(batch: &str) -> Result<PathBuf, String> {
    let fine = (1..=40).contains(&batch.len()) && batch.chars().all(|c| c.is_ascii_alphanumeric());
    let all = std::env::temp_dir().join(format!("tcursor-dropped-{}", std::process::id()));
    fine.then(|| all.join(batch))
        .ok_or_else(|| "The files could not be read.".into())
}

pub fn lay(dir: &Path, nth: usize, bytes: &[u8]) -> Result<(), String> {
    if nth >= MOST_FILES {
        return Err(format!("Up to {MOST_FILES} files can be added at once."));
    }
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join(nth.to_string()), bytes))
        .map_err(|e| e.to_string())
}

fn ending(name: &str) -> String {
    let ext = Path::new(name).extension();
    ext.map_or(String::new(), |e| e.to_string_lossy().to_ascii_lowercase())
}

#[derive(Default)]
pub struct Taken {
    pub assets: Vec<Asset>,
    // Why the last one that was left out did not work.
    pub missed: Option<String>,
}

// Puts everything that waits in the folder on the shelf, under the names it had. What a model brings along
// belongs to it and does not become an asset of its own.
pub fn take(root: &Path, dir: &Path, names: &[String]) -> Taken {
    let mut out = Taken::default();
    let own = dir.join("named");
    let mut files: Vec<(&String, PathBuf)> = Vec::new();
    for (i, name) in names.iter().enumerate() {
        // INVARIANT: a name never leads out of the folder.
        let plain = Path::new(name)
            .file_name()
            .is_some_and(|n| n == name.as_str());
        let to = own.join(name);
        let _ = std::fs::create_dir_all(&own);
        match plain && std::fs::rename(dir.join(i.to_string()), &to).is_ok() {
            true => files.push((name, to)),
            false => out.missed = Some(format!("\"{name}\" could not be read.")),
        }
    }
    let solid = |name: &str| SOLID.contains(&ending(name).as_str());
    files.sort_by_key(|(name, _)| !solid(name));
    let models = files.iter().any(|(name, _)| solid(name));
    let mut taken: HashSet<String> = HashSet::new();
    for (name, file) in files {
        let known = [&STILL[..], &MOVING, &SOLID, &["svg"]].concat();
        let part = models && !known.contains(&ending(name).as_str());
        if part || taken.contains(&name.to_lowercase()) {
            continue;
        }
        match added(root, &file) {
            Ok((a, beside)) => {
                out.assets.push(a);
                taken.extend(beside.iter().map(|n| n.to_lowercase()));
            }
            Err(e) => out.missed = Some(e),
        }
    }
    let _ = std::fs::remove_dir_all(dir);
    out
}
