use crate::encode::vfr_segments::join_left;
use crate::export::pipeline::ffio::probe_duration;
use crate::process::replace::replace;
use crate::session::paths::{takes_dir, ProjectPaths};
use crate::session::project::recents;
use crate::session::record::keep::claim::Claim;
use crate::session::sync::SyncLog;
use std::io;
use std::path::Path;

// `false` when there is nothing in the folder to save. An error may be gone at the next start: a full
// disk, or a file that another program holds.
fn mend(paths: &ProjectPaths) -> io::Result<bool> {
    let Ok(mut sync) = SyncLog::load(&paths.sync()) else {
        return Ok(false);
    };
    let video = paths.video();
    join_left(&video, &sync.frames)?;
    let secs = probe_duration(&video).unwrap_or(0.0);
    let Some(first) = sync.frames.first().filter(|_| secs > 0.0) else {
        return Ok(false);
    };
    let end = first + (secs * 1000.0).round() as u64;
    sync.frames.retain(|at| *at <= end);
    replace(&paths.sync(), |p| sync.save(p))?;
    Ok(true)
}

// The takes in `base` that a crash or a power cut ended, made openable.
pub fn interrupted(base: &Path) -> Vec<String> {
    let Ok(takes) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let mut saved = Vec::new();
    for folder in takes.flatten().map(|e| e.path()) {
        let Some(claim) = Claim::abandoned(&folder) else {
            continue;
        };
        let paths = ProjectPaths { folder };
        match mend(&paths) {
            Ok(true) => saved.push(paths.folder.to_string_lossy().into_owned()),
            Ok(false) => eprintln!("nothing to recover in {}", paths.folder.display()),
            Err(e) => {
                eprintln!("{} is not recovered yet: {e}", paths.folder.display());
                continue;
            }
        }
        claim.release();
    }
    saved
}

#[tauri::command]
pub async fn recover_takes() -> Vec<String> {
    let work = || {
        let saved = interrupted(&takes_dir());
        saved.iter().for_each(|folder| recents::touch(folder));
        saved
    };
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "recover_tests.rs"]
mod tests;
