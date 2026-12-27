//! Uninstalling. The recordings lie in `Videos\TCursor`, and nothing here ever goes near them.

use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_FLUSH};

use crate::child;
use crate::found::{self, Found, Own};
use crate::install::{close, remove_shared, Say};
use crate::job::{failed, Stop};
use crate::log;
use crate::product::{CLEANER, PRODUCT, REMOVER, THUMBS};
use crate::programs::Patience;
use crate::progress::{self, Step};
use crate::settings;

/// Windows lets go of a file a moment after the program that used it has ended.
const LETS_GO_IN: Duration = Duration::from_secs(5);

pub fn remove(found: &Found, settings_too: bool, patience: &Patience, say: Say) -> Result<(), Stop> {
    log::line(format!("removing {found:?}, settings too: {settings_too}"));
    say(Step::note("Preparing"));
    close(found, patience, say)?;
    if let Some(own) = &found.own {
        remove_own(own, say)?;
    }
    if let Some(shared) = &found.shared {
        say(Step::note("Removing the copy for everyone on this computer"));
        remove_shared(shared)?;
    }
    sweep_cache();
    if settings_too {
        settings::forget();
    }
    // Uninstallers up to 0.2.0 do not tell Explorer that .tcursor files have no icon any more.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_FLUSH, None, None) };
    say(progress::left(0, 1));
    Ok(())
}

fn remove_own(own: &Own, say: Say) -> Result<(), Stop> {
    if !own.cleaner().is_file() {
        let what = "The file that removes TCursor is missing. Run the setup, choose Repair, then uninstall.";
        return failed(what);
    }
    let before = progress::dir_bytes(&own.dir);
    let look = || say(progress::left(progress::dir_bytes(&own.dir), before));
    let code = child::run(&own.cleaner(), &format!("/S _?={}", own.dir.display()), look)?;
    if code != 0 {
        return failed(format!("The uninstaller ended with code {code}."));
    }
    if own.app().exists() {
        return failed(format!("Windows would not delete {}.", own.app().display()));
    }
    sweep(&own.dir);
    Ok(())
}

/// What NSIS leaves: itself, our own window, and the files of versions it never knew. The two
/// folders go as a whole only where the folder around them is TCursor's alone.
fn sweep(dir: &Path) {
    for file in [CLEANER, REMOVER, THUMBS] {
        until_gone(&dir.join(file), |p| std::fs::remove_file(p));
    }
    if dir.file_name().is_some_and(|name| name.eq_ignore_ascii_case(PRODUCT)) {
        for folder in ["assets", "resources"] {
            until_gone(&dir.join(folder), |p| std::fs::remove_dir_all(p));
        }
    }
    let is_empty = std::fs::read_dir(dir).is_ok_and(|mut left| left.next().is_none());
    if is_empty {
        until_gone(dir, |p| std::fs::remove_dir(p));
    } else if dir.exists() {
        log::line(format!("{} stays, there is something else in it", dir.display()));
    }
}

/// The app keeps the pictures of its backgrounds here, wherever it is installed itself.
fn sweep_cache() {
    let dir = found::local().join(PRODUCT);
    let _ = std::fs::remove_file(dir.join(THUMBS));
    let _ = std::fs::remove_dir(dir);
}

pub fn until_gone(path: &Path, delete: impl Fn(&Path) -> std::io::Result<()>) {
    let started = Instant::now();
    while path.exists() {
        match delete(path) {
            Ok(()) => return,
            Err(e) if started.elapsed() > LETS_GO_IN => {
                return log::line(format!("{} stays: {e}", path.display()));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn room(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("tcursor_sweep_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fill(dir: &Path) {
        fs::create_dir_all(dir.join("assets/cursorpacks/old")).unwrap();
        fs::write(dir.join("assets/cursorpacks/old/arrow.png"), b"x").unwrap();
        for file in [CLEANER, REMOVER, THUMBS] {
            fs::write(dir.join(file), b"x").unwrap();
        }
    }

    #[test]
    fn a_folder_of_its_own_goes_with_everything_an_old_version_left() {
        let room = room("own");
        let dir = room.join(PRODUCT);
        fill(&dir);
        sweep(&dir);
        assert!(!dir.exists());
        fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn what_tcursor_never_put_there_stays() {
        let room = room("guest");
        let dir = room.join(PRODUCT);
        fill(&dir);
        fs::write(dir.join("my notes.txt"), b"x").unwrap();
        sweep(&dir);
        let left: Vec<_> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(left, ["my notes.txt"]);
        fs::remove_dir_all(&room).unwrap();
    }

    #[test]
    fn in_a_shared_folder_only_the_known_files_go() {
        let dir = room("tools");
        fill(&dir);
        sweep(&dir);
        assert!(dir.join("assets/cursorpacks/old/arrow.png").exists());
        assert!(!dir.join(CLEANER).exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_that_is_still_in_use_is_deleted_as_soon_as_it_is_free() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = room("busy");
        let path = dir.join("busy.exe");
        fs::write(&path, b"x").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        let free = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            drop(held);
        });
        until_gone(&path, |p| fs::remove_file(p));
        assert!(!path.exists());
        free.join().unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }
}
