use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static LOST: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

fn lost() -> MutexGuard<'static, Option<HashSet<PathBuf>>> {
    LOST.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn note(edit: &Path) {
    lost()
        .get_or_insert_with(HashSet::new)
        .insert(edit.to_path_buf());
}

pub fn take(edit: &Path) -> bool {
    lost().as_mut().is_some_and(|l| l.remove(edit))
}
