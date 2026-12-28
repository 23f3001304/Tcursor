use crate::asr::models::{model_dir, url_for, ModelSpec};
use crate::process::fetch::{fetch, Want};
use crate::process::sha256::sha256_file;
use std::path::PathBuf;

// A model that was damaged after it was fetched is thrown away and fetched again.
fn whole(target: &std::path::Path, spec: &ModelSpec) -> bool {
    let whole = sha256_file(target).is_ok_and(|got| got == spec.sha256);
    if !whole {
        let _ = std::fs::remove_file(target);
    }
    whole
}

pub fn download_model(
    spec: &ModelSpec,
    on_progress: &dyn Fn(u64, u64),
    cancel: &dyn Fn() -> bool,
) -> Result<PathBuf, String> {
    let dir = model_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let target = dir.join(spec.file);
    if target.exists() && whole(&target, spec) {
        on_progress(spec.bytes, spec.bytes);
        return Ok(target);
    }
    let want = Want {
        url: &url_for(spec),
        to: &target,
        bytes: spec.bytes,
        sha256: spec.sha256,
    };
    fetch(&want, on_progress, cancel)?;
    Ok(target)
}

#[cfg(test)]
#[path = "download_tests.rs"]
mod tests;
