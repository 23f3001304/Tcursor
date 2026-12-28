mod list;
mod unzip;

use super::watch::Watch;
use crate::process::fetch::{fetch, part_of, Want};
pub use list::*;
use std::path::{Path, PathBuf};
use std::time::Instant;

const TELL_EVERY_MS: u128 = 100;
// In the folder of an unpacked zip: the hash of the zip it came from.
const FROM: &str = "from.txt";

fn there(folder: &Path, f: &File) -> bool {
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

// How many bytes are still to be fetched. Half a file counts as half.
pub fn missing(folder: &Path, pack: &Pack) -> u64 {
    let left = |f: &File| {
        let has = std::fs::metadata(part_of(&name(folder, f))).map_or(0, |m| m.len());
        // A whole part still has to be checked.
        f.bytes - has.min(f.bytes - 1)
    };
    let all = pack.files.iter().filter(|f| !there(folder, f));
    all.map(left).sum()
}

pub fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 950_000_000 => format!("{:.1} GB", b as f64 / 1e9),
        b => format!("{} MB", (b as f64 / 1e6).ceil()),
    }
}

fn unpacked(folder: &Path, f: &File) -> Result<(), String> {
    let (zip, to) = (name(folder, f), folder.join(f.to));
    let tmp = folder.join(format!("{}.tmp", f.to));
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_dir_all(&to);
    let done = std::fs::create_dir_all(&tmp)
        .map_err(|e| e.to_string())
        .and_then(|()| unzip::unzip(&zip, &tmp))
        .and_then(|()| {
            std::fs::write(tmp.join(FROM), f.sha256)
                .and_then(|()| std::fs::rename(&tmp, &to))
                .map_err(|e| e.to_string())
        });
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_file(&zip);
    done
}

// Fetches what is missing, one file after the other. INVARIANT: only ever called after the person said
// yes to the size.
pub fn get(folder: &Path, pack: &Pack, w: &Watch) -> Result<(), String> {
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("The folder {} cannot be used: {e}", folder.display()))?;
    let all = whole(pack);
    let mut done = 0;
    for f in pack.files {
        if !there(folder, f) {
            let to = name(folder, f);
            let made = to.parent().map_or(Ok(()), std::fs::create_dir_all);
            made.map_err(|e| e.to_string())?;
            let told = std::cell::Cell::new(None::<Instant>);
            let tell = |now: u64, _: u64| {
                let soon = |t: Instant| t.elapsed().as_millis() < TELL_EVERY_MS;
                if now < f.bytes && told.get().is_some_and(soon) {
                    return;
                }
                told.set(Some(Instant::now()));
                let line = format!("{} of {}", size(done + now), size(all));
                w.say(&line, (done + now) as f32 / all as f32);
            };
            let want = Want {
                url: f.url,
                to: &to,
                bytes: f.bytes,
                sha256: f.sha256,
            };
            let got = fetch(&want, &tell, &|| w.check().is_err());
            got.map_err(|e| w.check().err().unwrap_or(e))?;
            if f.zip() {
                unpacked(folder, f)?;
            }
        }
        done += f.bytes;
    }
    Ok(())
}

// A file that came in a zip, wherever it lies in there.
pub fn within(folder: &Path, name: &str) -> Option<PathBuf> {
    let mut open = vec![folder.to_path_buf()];
    while let Some(dir) = open.pop() {
        for one in std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()) {
            if one.is_dir() {
                open.push(one);
            } else if one
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
            {
                return Some(one);
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;
