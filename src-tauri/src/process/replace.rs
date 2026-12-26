use crate::process::proc::tmp_sibling;
use std::fs::{remove_file, rename, OpenOptions};
use std::io;
use std::path::Path;

// The old file stays until the new one is complete and on the disk, so a crash or a power cut in the
// middle leaves one or the other, never half of one.
pub fn replace(path: &Path, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let tmp = tmp_sibling(path);
    let on_disk = || OpenOptions::new().write(true).open(&tmp)?.sync_all();
    let done = write(&tmp)
        .and_then(|()| on_disk())
        .and_then(|()| rename(&tmp, path));
    if done.is_err() {
        let _ = remove_file(&tmp);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_that_fails_leaves_the_old_file_and_nothing_else() {
        let dir = std::env::temp_dir().join("tcursor-replace");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.json");
        replace(&path, |p| std::fs::write(p, "one")).unwrap();
        let failed = replace(&path, |p| {
            std::fs::write(p, "tw")?;
            Err(io::Error::other("disk full"))
        });
        assert!(failed.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "one");
        replace(&path, |p| std::fs::write(p, "three")).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "three");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    }
}
