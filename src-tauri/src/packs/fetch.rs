use super::unzip::unzip;
use super::{File, Pack};
use crate::process::fetch::{fetch, part_of, Want};
use std::path::{Path, PathBuf};
use std::time::Instant;

// What stays free for everything else on the disk.
const SPARE: u64 = 1 << 30;
const TELL_EVERY_MS: u128 = 100;
pub const STOPPED: &str = "Stopped.";
// In the folder of an unpacked zip: the hash of the zip it came from.
const FROM: &str = "from.txt";

pub fn there(folder: &Path, f: &File) -> bool {
    let to = folder.join(f.to);
    match f.zip() {
        true => {
            let from = std::fs::read_to_string(to.join(FROM));
            from.is_ok_and(|from| from == f.sha256) && within(&to, f.holds).is_some()
        }
        false => std::fs::metadata(to).is_ok_and(|m| m.len() == f.bytes),
    }
}

pub fn whole(pack: &Pack) -> u64 {
    pack.files.iter().map(|f| f.bytes).sum()
}

fn name(folder: &Path, f: &File) -> PathBuf {
    match f.zip() {
        true => folder.join(format!("{}.zip", f.to)),
        false => folder.join(f.to),
    }
}

fn part(folder: &Path, f: &File) -> u64 {
    std::fs::metadata(part_of(&name(folder, f))).map_or(0, |m| m.len())
}

// Whether some of a file is there.
pub fn begun(folder: &Path, f: &File) -> bool {
    there(folder, f) || part(folder, f) > 0
}

// How many bytes are still to be fetched. Half a file counts as half.
pub fn missing(folder: &Path, pack: &Pack) -> u64 {
    // A whole part still has to be checked.
    let left = |f: &File| f.bytes - part(folder, f).min(f.bytes - 1);
    let all = pack.files.iter().filter(|f| !there(folder, f));
    all.map(left).sum()
}

pub fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 950_000_000 => format!("{:.1} GB", b as f64 / 1e9),
        b => format!("{} MB", (b as f64 / 1e6).ceil()),
    }
}

pub fn room(folder: &Path, needs: u64, free: Option<u64>) -> Result<(), String> {
    match free {
        Some(free) if free < needs + SPARE => Err(format!(
            "There is not enough room in {}. {} are needed and {} are free. Pick another folder.",
            folder.display(),
            size(needs + SPARE),
            size(free)
        )),
        _ => Ok(()),
    }
}

fn unpacked(folder: &Path, f: &File) -> Result<(), String> {
    let (zip, to) = (name(folder, f), folder.join(f.to));
    let tmp = folder.join(format!("{}.tmp", f.to));
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_dir_all(&to);
    let done = std::fs::create_dir_all(&tmp)
        .map_err(|e| e.to_string())
        .and_then(|()| unzip(&zip, &tmp))
        .and_then(|()| {
            std::fs::write(tmp.join(FROM), f.sha256)
                .and_then(|()| std::fs::rename(&tmp, &to))
                .map_err(|e| e.to_string())
        });
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_file(&zip);
    done
}

// Fetches what is missing, one file after the other, and tells how many bytes are there. INVARIANT: only ever called
// after the person said yes to the size.
pub fn get(
    folder: &Path,
    pack: &Pack,
    tell: &dyn Fn(u64),
    stop: &dyn Fn() -> bool,
) -> Result<(), String> {
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("The folder {} cannot be used: {e}", folder.display()))?;
    let needs = missing(folder, pack);
    room(folder, needs, crate::platform::free_bytes(folder))?;
    let mut done = 0;
    for f in pack.files {
        if !there(folder, f) {
            let to = name(folder, f);
            let made = to.parent().map_or(Ok(()), std::fs::create_dir_all);
            made.map_err(|e| e.to_string())?;
            let told = std::cell::Cell::new(None::<Instant>);
            let now = |now: u64, _: u64| {
                let soon = |t: Instant| t.elapsed().as_millis() < TELL_EVERY_MS;
                if now < f.bytes && told.get().is_some_and(soon) {
                    return;
                }
                told.set(Some(Instant::now()));
                tell(done + now);
            };
            let want = Want {
                url: f.url,
                to: &to,
                bytes: f.bytes,
                sha256: f.sha256,
            };
            fetch(&want, &now, stop).map_err(|e| if stop() { STOPPED.into() } else { e })?;
            if f.zip() {
                unpacked(folder, f)?;
            }
        }
        done += f.bytes;
    }
    Ok(())
}

// Takes away what was fetched, also what is only half there, and nothing else in the folder. `keep`: files that
// something else still needs.
pub fn remove(folder: &Path, pack: &Pack, keep: &dyn Fn(&File) -> bool) -> Result<(), String> {
    for f in pack.files.iter().filter(|f| !keep(f)) {
        let (to, own) = (folder.join(f.to), name(folder, f));
        let gone = match to.is_dir() {
            true => std::fs::remove_dir_all(&to),
            false if to.is_file() => std::fs::remove_file(&to),
            false => Ok(()),
        };
        gone.map_err(|e| format!("{} could not be removed: {e}", to.display()))?;
        let _ = std::fs::remove_file(part_of(&own));
        let _ = std::fs::remove_file(&own);
        // Folders of ours that are empty now. Others stay.
        let _ = to.parent().map(std::fs::remove_dir);
    }
    let _ = std::fs::remove_dir(folder);
    Ok(())
}

// Tests play the programs with small scripts, a trial on a bench runs the real ones.
fn ends() -> &'static str {
    #[cfg(test)]
    if std::env::var_os(crate::settings::store::BENCH).is_none() {
        return "cmd";
    }
    "exe"
}

// A program or library that came in a zip, wherever it lies in there.
pub fn within(folder: &Path, name: &str) -> Option<PathBuf> {
    let name = match name.contains('.') {
        true => name.to_string(),
        false => format!("{name}.{}", ends()),
    };
    let mut open = vec![folder.to_path_buf()];
    while let Some(dir) = open.pop() {
        for one in std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()) {
            if one.is_dir() {
                open.push(one);
            } else if one
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case(&name))
            {
                return Some(one);
            }
        }
    }
    None
}

pub fn program(folder: &Path, zip: &str, name: &str) -> Option<PathBuf> {
    within(&folder.join(zip), name)
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;
