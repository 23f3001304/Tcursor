use super::add::{add, keep, list, remove, rename};
use super::{home, look, Asset, THUMB};
use crate::edit::art::Art;
use serde::Serialize;
use std::path::{Path, PathBuf};

// An asset with the small picture of it, if a file shows one.
#[derive(Serialize, Clone, Debug)]
pub struct Shown {
    #[serde(flatten)]
    pub asset: Asset,
    pub thumb: Option<PathBuf>,
}

fn shown(root: &Path, asset: Asset) -> Shown {
    let thumb = Some(root.join(&asset.id).join(THUMB)).filter(|t| t.is_file());
    Shown { asset, thumb }
}

async fn apart<T: Send + 'static>(
    run: impl FnOnce(&Path) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || run(&home()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn asset_list() -> Result<Vec<Shown>, String> {
    apart(|root| Ok(list(root).into_iter().map(|a| shown(root, a)).collect())).await
}

#[tauri::command]
pub async fn asset_add(path: String) -> Result<Shown, String> {
    apart(move |root| add(root, Path::new(&path)).map(|a| shown(root, a))).await
}

#[tauri::command]
pub async fn asset_keep(art: Art, name: String) -> Result<Shown, String> {
    apart(move |root| keep(root, &art, &name).map(|a| shown(root, a))).await
}

#[tauri::command]
pub async fn asset_rename(id: String, name: String) -> Result<Shown, String> {
    apart(move |root| rename(root, &id, &name).map(|a| shown(root, a))).await
}

#[tauri::command]
pub async fn asset_remove(id: String) -> Result<(), String> {
    apart(move |root| {
        remove(root, &id)?;
        look::forget(&id);
        Ok(())
    })
    .await
}
