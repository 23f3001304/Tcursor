use crate::asr::models::{is_installed, vad_path, MODELS};
use crate::packs;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter};

#[derive(serde::Serialize)]
pub struct ModelDto {
    pub id: String,
    pub label: String,
    pub bytes: u64,
    pub installed: bool,
    pub multilingual: bool,
    // What it is called where models are downloaded.
    pub pack: &'static str,
}

#[tauri::command]
pub fn whisper_models() -> Vec<ModelDto> {
    MODELS
        .iter()
        .map(|m| ModelDto {
            id: m.id.to_string(),
            label: m.label.to_string(),
            bytes: packs::whole(m.pack),
            installed: is_installed(m.id),
            multilingual: m.multilingual,
            pack: m.pack.key,
        })
        .collect()
}

#[derive(serde::Serialize, Clone)]
pub struct Progress {
    pub phase: String,
    pub pct: u32,
}

static TRANSCRIBING: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn busy() -> &'static Mutex<HashSet<String>> {
    TRANSCRIBING.get_or_init(Default::default)
}

// Whether any recording is being listened to.
pub fn listening() -> bool {
    !busy().lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

fn running(folder: &str) -> bool {
    busy()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .contains(folder)
}

fn start(folder: &str) -> bool {
    busy()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(folder.to_string())
}

fn finish(folder: &str) {
    busy()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(folder);
}

fn progress(app: &AppHandle, phase: &str, pct: u32) {
    let _ = app.emit(
        "asr-progress",
        Progress {
            phase: phase.to_string(),
            pct,
        },
    );
}

#[tauri::command]
pub fn transcribe_project(folder: String, app: AppHandle) {
    if !start(&folder) {
        return;
    }
    std::thread::spawn(move || {
        let outcome = run(&folder, &app);
        finish(&folder);
        match outcome {
            Ok(n) => {
                let _ = app.emit("asr-done", n);
            }
            Err(e) => {
                let _ = app.emit("asr-error", e);
            }
        }
    });
}

fn run(folder: &str, app: &AppHandle) -> Result<u32, String> {
    let paths = crate::session::paths::ProjectPaths {
        folder: std::path::PathBuf::from(folder),
    };
    let style = crate::edit::seed::load_or_seed(&paths).settings.captions;
    let spec = crate::asr::models::resolve_model(&style)?;
    if !is_installed(spec.id) {
        return Err(format!(
            "{} is not downloaded yet. Download it from the Captions panel.",
            spec.label
        ));
    }
    let src = crate::asr::audio::pick_source(&paths)
        .ok_or("This recording has no audio to transcribe.")?;
    progress(app, "decode", 0);
    let pcm = crate::asr::audio::decode_16k_mono(&crate::asr::audio::wav_for(&paths, src))?;
    progress(app, "decode", 100);
    let params = crate::asr::whisper::AsrParams {
        model_path: crate::asr::models::model_path(spec.id),
        language: style.language.clone(),
        threads: crate::asr::whisper::default_threads(),
        vad_model: vad_path(),
    };
    let tokens = crate::asr::whisper::transcribe(
        &pcm,
        &params,
        &|pct| progress(app, "transcribe", pct),
        &|| !running(folder),
    )?;
    let words = crate::asr::audio::shift_words(
        crate::asr::words::words_from_tokens(&tokens),
        crate::asr::audio::source_shift_ms(&paths, src),
    );
    let captions =
        crate::asr::group::group_words(&words, &crate::asr::group::GroupLimits::default());
    let count = captions.len() as u32;
    crate::edit::commands::apply_saved(
        folder,
        crate::edit::ops::api::EditOp::SetCaptions { captions },
    )?;
    Ok(count)
}
