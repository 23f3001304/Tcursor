use super::ABOUT;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

// Tests run side by side and open many more, and none may push another one's shelf out of sight.
const MOST: usize = if cfg!(test) { 10_000 } else { 24 };

static OPEN: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

// Where the user's own shelf is.
pub fn home() -> PathBuf {
    #[cfg(test)]
    if let Some(own) = std::env::var_os(crate::make::setup::BENCH) {
        return PathBuf::from(own).join("assets");
    }
    dirs_next::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("TCursor")
        .join("assets")
}

pub(super) fn within(project: &Path) -> PathBuf {
    project.join("assets")
}

// A project that brings its own copies of what it uses. They are looked for there first.
pub fn also(project: &Path) {
    let own = within(project);
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    if open.last() == Some(&own) {
        return;
    }
    open.retain(|p| *p != own);
    open.push(own);
    if open.len() > MOST {
        open.remove(0);
    }
}

// All shelves that can be seen now: the one of the project opened last, and the user's own.
pub fn near() -> Vec<PathBuf> {
    let open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    open.last().cloned().into_iter().chain([home()]).collect()
}

// INVARIANT: an id is one plain folder name, whatever a project from somewhere else says.
pub(super) fn plain(id: &str) -> bool {
    let fine = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    (1..=64).contains(&id.len()) && id.chars().all(fine)
}

pub(super) fn find(id: &str) -> Option<PathBuf> {
    if !plain(id) {
        return None;
    }
    let mut all = OPEN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    all.reverse();
    all.push(home());
    let all = all.into_iter().map(|root| root.join(id));
    all.into_iter().find(|dir| dir.join(ABOUT).is_file())
}
