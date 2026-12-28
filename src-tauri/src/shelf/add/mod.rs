pub mod dropped;
mod files;
mod made;
mod own;
mod solid;

use super::brought::{copy, used};
use super::{Asset, Kind, ABOUT, DRAWING};
use crate::edit::art::{svg, Art};
use files::{moving, still};
pub use made::{made, New};
pub use own::{list, remove, rename};
use solid::{solid, Whole};
use std::path::{Path, PathBuf};

pub const STILL: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];
pub const MOVING: [&str; 5] = ["gif", "apng", "webm", "mov", "mp4"];
pub const SOLID: [&str; 3] = ["glb", "gltf", "obj"];

const MOST_BYTES: u64 = 400 << 20;

pub fn number(bytes: &[u8]) -> u32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in bytes {
        h = (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h ^ (h >> 32)) as u32
}

// "My Fox (2).png" as "my-fox-2".
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        match c.to_ascii_lowercase() {
            c if c.is_ascii_alphanumeric() => out.push(c),
            _ if !out.ends_with('-') && !out.is_empty() => out.push('-'),
            _ => {}
        }
        if out.len() >= 28 {
            break;
        }
    }
    let out = out.trim_matches('-');
    if out.is_empty() {
        "asset".into()
    } else {
        out.into()
    }
}

fn now_ms() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_millis() as u64)
}

fn write_art(dir: &Path, art: &Art, a: &mut Asset) -> Result<(), String> {
    a.kind = Kind::Drawing;
    a.size = art.size;
    a.parts = art
        .all()
        .iter()
        .map(|p| p.id.clone())
        .filter(|id| !id.is_empty())
        .collect();
    let text = serde_json::to_vec(art).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(DRAWING), text).map_err(|e| e.to_string())
}

// Makes the asset in a folder beside its place, so that a half made one is never seen.
fn put(
    root: &Path,
    mut a: Asset,
    fill: impl FnOnce(&Path, &mut Asset) -> Result<(), String>,
) -> Result<Asset, String> {
    let to = root.join(&a.id);
    if let Some(known) = super::look::read(&to) {
        return Ok(known);
    }
    let tmp = root.join(format!(".{}-{}", a.id, std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let made = std::fs::create_dir_all(&tmp).map_err(|e| e.to_string());
    let made = made.and_then(|()| fill(&tmp, &mut a)).and_then(|()| {
        let text = serde_json::to_vec_pretty(&a).map_err(|e| e.to_string())?;
        std::fs::write(tmp.join(ABOUT), text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &to).map_err(|e| e.to_string())
    });
    if made.is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    super::forget(&a.id);
    made.map(|()| a)
}

fn stem(file: &Path) -> String {
    let name = file.file_stem().map(|n| n.to_string_lossy().into_owned());
    name.filter(|n| !n.trim().is_empty())
        .unwrap_or("Asset".into())
}

// Puts a file of the user on the shelf in `root`.
pub fn add(root: &Path, src: &Path) -> Result<Asset, String> {
    added(root, src).map(|(a, _)| a)
}

// The asset, and the names of the files beside it that it took along.
fn added(root: &Path, src: &Path) -> Result<(Asset, Vec<String>), String> {
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    let ext = ext.unwrap_or_default();
    let size = std::fs::metadata(src)
        .map_err(|e| format!("The file cannot be read: {e}"))?
        .len();
    if size > MOST_BYTES {
        return Err("This file is too large. Up to 400 MB can be added.".into());
    }
    let bytes = std::fs::read(src).map_err(|e| format!("The file cannot be read: {e}"))?;
    let name = stem(src);
    let a = Asset {
        id: format!("{}-{:08x}", slug(&name), number(&bytes)),
        name: name.clone(),
        from: src
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        added_ms: now_ms(),
        ..Asset::default()
    };
    let mut beside = Vec::new();
    let made = match ext.as_str() {
        "svg" => {
            let drawn = svg::read(&String::from_utf8_lossy(&bytes))?;
            let art = Art {
                say: name,
                size: drawn.size,
                parts: drawn.parts,
                ..Art::default()
            };
            put(root, a, |dir, a| {
                std::fs::write(dir.join("source.svg"), &bytes).map_err(|e| e.to_string())?;
                write_art(dir, &art, a)
            })
        }
        e if STILL.contains(&e) => put(root, a, |dir, a| still(dir, src, a)),
        e if MOVING.contains(&e) => put(root, a, |dir, a| moving(dir, src, e, a)),
        e if SOLID.contains(&e) => {
            let whole = Whole::read(src, &bytes)?;
            beside = whole.names();
            let id = format!("{}-{:08x}", slug(&name), whole.number(number(&bytes)));
            put(root, Asset { id, ..a }, |dir, a| {
                solid(dir, src, &bytes, whole, a)
            })
        }
        "fbx" | "blend" | "usdz" | "stl" | "dae" => Err(format!(
            "A .{ext} file cannot be read. Open it in the program it was made with, export it as .glb and add that."
        )),
        _ => Err(format!(
            "\"{ext}\" files cannot be added. Use svg, {}, {} or {}.",
            STILL.join(", "),
            MOVING.join(", "),
            SOLID.join(", ")
        )),
    };
    made.map(|a| (a, beside))
}

// Puts a graphic on the shelf in `root`, together with what it uses.
pub fn keep(root: &Path, art: &Art, name: &str) -> Result<Asset, String> {
    let bytes = serde_json::to_vec(art).map_err(|e| e.to_string())?;
    let name = if name.trim().is_empty() {
        art.say.trim()
    } else {
        name.trim()
    };
    let name = if name.is_empty() { "Graphic" } else { name };
    for id in used(std::iter::once(art)) {
        let to: PathBuf = root.join(&id);
        if let Some(from) = super::look::dir(&id).filter(|_| !to.join(ABOUT).is_file()) {
            copy(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    let a = Asset {
        id: format!("{}-{:08x}", slug(name), number(&bytes)),
        name: name.chars().take(60).collect(),
        added_ms: now_ms(),
        ..Asset::default()
    };
    put(root, a, |dir, a| write_art(dir, art, a))
}
