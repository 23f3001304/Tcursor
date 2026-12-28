use super::fetch::{room, STOPPED};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const CHUNK: usize = 4 << 20;

// Every file below a folder, by its way from there, and how long it is.
fn all(folder: &Path) -> std::io::Result<Vec<(PathBuf, u64)>> {
    let (mut found, mut open) = (Vec::new(), vec![folder.to_path_buf()]);
    while let Some(dir) = open.pop() {
        for one in std::fs::read_dir(dir)? {
            let one = one?;
            match one.file_type()?.is_dir() {
                true => open.push(one.path()),
                false => {
                    let way = one.path().strip_prefix(folder).map(Path::to_path_buf);
                    found.push((way.map_err(std::io::Error::other)?, one.metadata()?.len()));
                }
            }
        }
    }
    Ok(found)
}

fn copy(
    from: &Path,
    to: &Path,
    step: &mut dyn FnMut(u64) -> Result<(), String>,
) -> Result<(), String> {
    let told = |e: std::io::Error| format!("{} could not be moved: {e}", from.display());
    to.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .map_err(told)?;
    let (mut a, mut b) = (
        File::open(from).map_err(told)?,
        File::create(to).map_err(told)?,
    );
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = a.read(&mut buf).map_err(told)?;
        if n == 0 {
            return b.sync_all().map_err(told);
        }
        b.write_all(&buf[..n]).map_err(told)?;
        step(n as u64)?;
    }
}

// Takes away files, and the folders they leave empty.
fn gone(folder: &Path, files: &[(PathBuf, u64)]) {
    for (way, _) in files {
        let file = folder.join(way);
        let _ = std::fs::remove_file(&file);
        let mut up = file.parent();
        while let Some(dir) = up.filter(|d| d.starts_with(folder) && std::fs::remove_dir(d).is_ok())
        {
            up = dir.parent();
        }
    }
}

// Everything goes from one folder to another. INVARIANT: the old files go only after all of them are in the new place
// and `keep` has written down where that is, so that a stop or an error loses nothing.
pub fn shift(
    from: &Path,
    to: &Path,
    keep: &dyn Fn() -> Result<(), String>,
    tell: &dyn Fn(f32),
    stop: &dyn Fn() -> bool,
) -> Result<(), String> {
    if to.starts_with(from) || from.starts_with(to) {
        return Err("Pick a folder that is not inside the old one.".into());
    }
    let files = match from.exists() {
        true => all(from).map_err(|e| format!("{} cannot be read: {e}", from.display()))?,
        false => Vec::new(),
    };
    if files.is_empty() {
        return keep();
    }
    // On the same disk nothing has to be copied.
    if !to.exists() && std::fs::rename(from, to).is_ok() {
        return keep().inspect_err(|_| drop(std::fs::rename(to, from)));
    }
    if let Some((there, _)) = files.iter().find(|(way, _)| to.join(way).exists()) {
        let there = to.join(there);
        return Err(format!(
            "{} is there already. Pick an empty folder.",
            there.display()
        ));
    }
    let needs: u64 = files.iter().map(|(_, len)| len).sum();
    let mut near = to;
    while let Some(up) = near.parent().filter(|_| !near.exists()) {
        near = up;
    }
    room(near, needs, crate::platform::free_bytes(near))?;
    let mut done = 0u64;
    let mut step = |n: u64| {
        done += n;
        tell(done as f32 / needs.max(1) as f32);
        if stop() {
            Err(STOPPED.into())
        } else {
            Ok(())
        }
    };
    let mut go = || {
        for (way, _) in &files {
            copy(&from.join(way), &to.join(way), &mut step)?;
        }
        keep()
    };
    go().inspect_err(|_| gone(to, &files))?;
    gone(from, &files);
    Ok(())
}

#[cfg(test)]
#[path = "moving_tests.rs"]
mod tests;
