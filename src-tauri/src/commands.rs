use serde::Serialize;
use std::sync::Arc;

use crate::platform::Platform;
use crate::ports::capture::{TargetId, TargetKind, TargetPicture};

#[derive(Serialize)]
pub struct DisplayInfo {
    pub id: String,
    pub label: String,
    pub kind: String,
}

#[derive(Serialize)]
pub struct AudioInfo {
    pub id: String,
    pub label: String,
}

#[tauri::command]
pub fn list_displays(platform: tauri::State<'_, Arc<Platform>>) -> Vec<DisplayInfo> {
    platform
        .capture
        .list_targets()
        .into_iter()
        .map(|t| DisplayInfo {
            id: t.id.to_string(),
            label: t.label,
            kind: match t.kind {
                TargetKind::Window => "window".into(),
                TargetKind::Display => "display".into(),
            },
        })
        .collect()
}

fn default_first(mut names: Vec<String>, default: Option<String>) -> Vec<AudioInfo> {
    names.sort_by_key(|n| Some(n) != default.as_ref());
    names
        .into_iter()
        .map(|name| AudioInfo {
            id: name.clone(),
            label: name,
        })
        .collect()
}

#[tauri::command]
pub async fn target_thumbnail(
    id: String,
    max_w: u32,
    platform: tauri::State<'_, Arc<Platform>>,
) -> Result<Option<String>, String> {
    let platform = platform.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let target = TargetId::from_arg(Some(&id));
        platform
            .capture
            .picture(&target, max_w)
            .and_then(|p| jpeg_url(&p))
    })
    .await
    .map_err(|e| e.to_string())
}

pub(crate) fn jpeg(p: &TargetPicture) -> Option<Vec<u8>> {
    let (w, h) = (u16::try_from(p.w).ok()?, u16::try_from(p.h).ok()?);
    let mut jpeg = Vec::new();
    jpeg_encoder::Encoder::new(&mut jpeg, 82)
        .encode(&p.bgra, w, h, jpeg_encoder::ColorType::Bgra)
        .ok()?;
    Some(jpeg)
}

fn jpeg_url(p: &TargetPicture) -> Option<String> {
    let text = crate::export::preview::base64_encode(&jpeg(p)?);
    Some(format!("data:image/jpeg;base64,{text}"))
}

#[tauri::command]
pub fn list_audio_inputs() -> Vec<AudioInfo> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let names = host
        .input_devices()
        .map(|it| it.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default();
    default_first(
        names,
        host.default_input_device().and_then(|d| d.name().ok()),
    )
}

#[tauri::command]
pub fn append_webcam(folder: String, bytes: Vec<u8>, segment: Option<u32>) -> Result<(), String> {
    use std::io::Write;
    let name = crate::session::record::webcam_segments::webcam_segment_name(segment);
    let path = std::path::Path::new(&folder).join(name);
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(&bytes).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_project(
    folder: String,
    settings: crate::export::settings::ExportSettings,
    app: tauri::AppHandle,
) -> Result<(), String> {
    crate::export::pipeline::run::run_export(app, folder, settings)
}

#[tauri::command]
pub fn get_settings() -> crate::settings::model::Settings {
    crate::settings::store::load()
}

#[tauri::command]
pub fn set_settings(settings: crate::settings::model::Settings) -> Result<(), String> {
    crate::shell::brand_icon::set_moving(settings.ui.animated_brand);
    crate::settings::store::save(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_capturable(
    app: tauri::AppHandle,
    capturable: bool,
    platform: tauri::State<'_, Arc<Platform>>,
) -> bool {
    use tauri::Manager;
    match app
        .get_webview_window("main")
        .as_ref()
        .and_then(crate::shell::window::handle)
    {
        Some(h) => platform.system.exclude_from_capture(h, !capturable),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_travels_as_a_jpeg_address() {
        let p = TargetPicture {
            bgra: vec![200; 8 * 4 * 4],
            w: 8,
            h: 4,
        };
        let url = jpeg_url(&p).unwrap();
        assert!(url.starts_with("data:image/jpeg;base64,/9j/"), "{url}");
        let empty = TargetPicture {
            bgra: Vec::new(),
            w: 70_000,
            h: 4,
        };
        assert!(jpeg_url(&empty).is_none());
    }

    #[test]
    fn the_microphone_windows_uses_is_offered_first() {
        let names = || vec!["Virtual mic".to_string(), "Real mic".to_string()];
        let ids = |list: Vec<AudioInfo>| list.into_iter().map(|a| a.id).collect::<Vec<_>>();
        let list = default_first(names(), Some("Real mic".into()));
        assert_eq!(ids(list), ["Real mic", "Virtual mic"]);
        assert_eq!(ids(default_first(names(), None)), names());
    }
}
