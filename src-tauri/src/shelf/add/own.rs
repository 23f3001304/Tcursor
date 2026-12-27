use crate::shelf::{forget, look, roots, Asset, ABOUT};
use std::path::{Path, PathBuf};

// Everything on the shelf in `root`, the newest first.
pub fn list(root: &Path) -> Vec<Asset> {
    let all = std::fs::read_dir(root).into_iter().flatten().flatten();
    let all = all.map(|d| d.path()).filter(|d| {
        d.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(roots::plain)
    });
    let mut all: Vec<Asset> = all.filter_map(|d| look::read(&d)).collect();
    all.sort_by(|a, b| b.added_ms.cmp(&a.added_ms).then(a.id.cmp(&b.id)));
    all
}

fn own(root: &Path, id: &str) -> Result<PathBuf, String> {
    let dir = root.join(id);
    let there = roots::plain(id) && dir.join(ABOUT).is_file();
    there
        .then_some(dir)
        .ok_or("This asset is no longer there.".into())
}

pub fn rename(root: &Path, id: &str, name: &str) -> Result<Asset, String> {
    let dir = own(root, id)?;
    let mut a = look::read(&dir).ok_or("This asset cannot be read.")?;
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() {
        return Err("A name is needed.".into());
    }
    a.name = name;
    let text = serde_json::to_vec_pretty(&a).map_err(|e| e.to_string())?;
    let tmp = crate::process::proc::tmp_sibling(&dir.join(ABOUT));
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join(ABOUT)).map_err(|e| e.to_string())?;
    forget(id);
    Ok(a)
}

// Films that use it have their own copy.
pub fn remove(root: &Path, id: &str) -> Result<(), String> {
    std::fs::remove_dir_all(own(root, id)?).map_err(|e| e.to_string())?;
    forget(id);
    Ok(())
}
