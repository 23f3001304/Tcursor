use super::add::{add, dropped, keep, list, remove, rename};
use super::{home, look, Asset, THUMB};
use crate::edit::art::ready::photos::PHOTOS;
use crate::edit::art::Art;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::ipc::InvokeBody;

// An asset with the small picture of it, if a file shows one.
#[derive(Serialize, Clone, Debug)]
pub struct Shown {
    #[serde(flatten)]
    pub asset: Asset,
    pub thumb: Option<PathBuf>,
}

pub fn shown(root: &Path, asset: Asset) -> Shown {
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

// The photographs that come with TCursor.
#[tauri::command]
pub async fn asset_photos() -> Result<Vec<Shown>, String> {
    let one = |id: &str| {
        look::asset(id).map(|a| Shown {
            asset: (*a).clone(),
            thumb: None,
        })
    };
    apart(move |_| Ok(PHOTOS.iter().filter_map(|p| one(p.id)).collect())).await
}

#[tauri::command]
pub async fn asset_add(path: String) -> Result<Shown, String> {
    apart(move |root| add(root, Path::new(&path)).map(|a| shown(root, a))).await
}

// What was dropped and is on the shelf now, and why something else is not.
#[derive(Serialize, Clone, Debug)]
pub struct Dropped {
    pub assets: Vec<Shown>,
    pub missed: Option<String>,
}

// One dropped file. Its bytes are the body, and the headers say which one of which batch it is.
#[tauri::command]
pub async fn asset_lay(request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let said = |key: &str| request.headers().get(key).and_then(|v| v.to_str().ok());
    let dir = dropped::room(said("batch").unwrap_or_default())?;
    let nth = said("nth").and_then(|n| n.parse().ok()).unwrap_or(0);
    let bytes = match request.body() {
        InvokeBody::Raw(bytes) => bytes.clone(),
        InvokeBody::Json(all) => {
            serde_json::from_value(all.clone()).map_err(|_| "The file could not be read.")?
        }
    };
    apart(move |_| dropped::lay(&dir, nth, &bytes)).await
}

#[tauri::command]
pub async fn asset_dropped(batch: String, names: Vec<String>) -> Result<Dropped, String> {
    let dir = dropped::room(&batch)?;
    apart(move |root| {
        let got = dropped::take(root, &dir, &names);
        Ok(Dropped {
            assets: got.assets.into_iter().map(|a| shown(root, a)).collect(),
            missed: got.missed,
        })
    })
    .await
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
