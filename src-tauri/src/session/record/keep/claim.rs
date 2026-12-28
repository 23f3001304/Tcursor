use std::fs::{remove_file, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

const NAME: &str = "recording.lock";

// A file in the folder of a take that is still running, held locked by the TCursor that records it.
// Windows lets go of the lock when that program ends, however it ends.
pub struct Claim {
    file: File,
    path: PathBuf,
}

fn lock(path: PathBuf, file: File) -> Option<Claim> {
    file.try_lock().ok()?;
    Some(Claim { file, path })
}

impl Claim {
    pub fn take(folder: &Path) -> Option<Self> {
        let path = folder.join(NAME);
        lock(path.clone(), File::create(path).ok()?)
    }

    pub fn abandoned(folder: &Path) -> Option<Self> {
        let path = folder.join(NAME);
        let file = OpenOptions::new().write(true).open(&path).ok()?;
        lock(path, file)
    }

    // Whether some TCursor records a take in `base` right now.
    pub fn running(base: &Path) -> bool {
        let takes = std::fs::read_dir(base).into_iter().flatten().flatten();
        let mut held = takes.filter_map(|take| {
            let path = take.path().join(NAME);
            OpenOptions::new().write(true).open(path).ok()
        });
        held.any(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
    }

    pub fn release(self) {
        let Self { file, path } = self;
        drop(file);
        let _ = remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_take_whose_program_is_gone_counts_as_abandoned() {
        let dir = std::env::temp_dir().join("tcursor-claim");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Claim::abandoned(&dir).is_none(), "nothing was recorded");
        let running = Claim::take(&dir).unwrap();
        assert!(Claim::abandoned(&dir).is_none(), "still being recorded");
        drop(running);
        let left = Claim::abandoned(&dir).expect("its program is gone");
        left.release();
        assert!(Claim::abandoned(&dir).is_none(), "already dealt with");
    }

    #[test]
    fn a_take_that_runs_is_seen_from_outside_and_one_that_was_left_is_not() {
        let base = std::env::temp_dir().join("tcursor-claim-running");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("one")).unwrap();
        assert!(!Claim::running(&base));
        let running = Claim::take(&base.join("one")).unwrap();
        assert!(Claim::running(&base));
        drop(running);
        assert!(!Claim::running(&base), "its program is gone");
        assert!(Claim::abandoned(&base.join("one")).is_some());
    }
}
