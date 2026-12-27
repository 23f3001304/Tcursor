use super::compose::{composite_from, PreviewAt};
use super::film::Film;
use crate::edit::model::EditDoc;
use crate::export::render::{FrameRenderer, RenderMeta};
use crate::export::types::Aspect;
use crate::platform::Platform;
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use crate::settings::cursor::CursorStyle;
use crate::settings::model::ThemeMode;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;

// INVARIANT: every setting `FrameRenderer::new` turns into pixels and `reload_edit` leaves alone is
// listed here. One that is missing keeps its old look in the preview until the project is reopened.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Built {
    aspect: Aspect,
    cursor: (CursorStyle, String),
    theme: ThemeMode,
}

impl Built {
    fn of(doc: &EditDoc) -> Self {
        Self {
            aspect: doc.aspect,
            cursor: (doc.settings.cursor.style, doc.settings.cursor.pack.clone()),
            theme: doc.settings.ui.theme,
        }
    }
}

fn saved(paths: &ProjectPaths) -> Option<u64> {
    let mut h = DefaultHasher::new();
    std::fs::read(paths.edit()).ok()?.hash(&mut h);
    Some(h.finish())
}

// Changing an effect under a resting playhead asks for the same moment over and over.
const KEPT: usize = 6;

pub(crate) struct Cached {
    pub folder: String,
    pub saved: Option<u64>,
    pub built: Built,
    pub film: Film,
    pub renderer: FrameRenderer,
    pub meta: RenderMeta,
}

pub(crate) struct WarmSlot<T> {
    cell: Mutex<Option<T>>,
    gate: Mutex<()>,
}

impl<T> Default for WarmSlot<T> {
    fn default() -> Self {
        Self {
            cell: Mutex::new(None),
            gate: Mutex::new(()),
        }
    }
}

impl<T> WarmSlot<T> {
    pub(crate) fn with<R>(
        &self,
        reuse: impl FnOnce(T) -> Option<T>,
        make: impl FnOnce() -> Result<T, String>,
        work: impl FnOnce(&mut T) -> Result<R, String>,
    ) -> Result<R, String> {
        let _gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        let taken = self.cell.lock().unwrap_or_else(|e| e.into_inner()).take();
        let mut entry = match taken.and_then(reuse) {
            Some(e) => e,
            None => make()?,
        };
        let out = work(&mut entry);
        *self.cell.lock().unwrap_or_else(|e| e.into_inner()) = Some(entry);
        out
    }

    #[cfg(test)]
    pub(crate) fn cell_free(&self) -> bool {
        self.cell.try_lock().is_ok()
    }

    #[cfg(test)]
    pub(crate) fn is_warm(&self) -> bool {
        self.cell
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
    }
}

#[derive(Default)]
pub struct PreviewSession {
    slot: WarmSlot<Cached>,
    webcam: AtomicBool,
}

impl PreviewSession {
    pub fn has_webcam(&self) -> bool {
        self.webcam.load(Ordering::Relaxed)
    }
}

fn reuse(mut c: Cached, folder: &str, saved: Option<u64>, paths: &ProjectPaths) -> Option<Cached> {
    if c.folder != folder {
        return None;
    }
    if c.saved == saved {
        return Some(c);
    }
    let doc = crate::edit::seed::load_or_seed(paths);
    if c.built != Built::of(&doc) {
        return None;
    }
    c.renderer.reload_edit(paths);
    c.meta.trim = doc.trim;
    c.meta.audio_offset_ms = doc.settings.audio_offset_ms;
    c.meta.mic_volume = doc.settings.audio_mic_volume;
    c.meta.sys_volume = doc.settings.audio_sys_volume;
    c.saved = saved;
    Some(c)
}

fn build(
    folder: &str,
    saved: Option<u64>,
    paths: &ProjectPaths,
    system: &dyn SystemPort,
) -> Result<Cached, String> {
    let built = Built::of(&crate::edit::seed::load_or_seed(paths));
    let (renderer, meta) = super::build_renderer(paths, system).map_err(|e| e.to_string())?;
    Ok(Cached {
        folder: folder.to_string(),
        saved,
        built,
        film: Film::of(paths).keeping(KEPT),
        renderer,
        meta,
    })
}

impl Cached {
    pub fn picture(&mut self, at: PreviewAt) -> Result<Vec<u8>, String> {
        composite_from(&mut self.renderer, &self.meta, &mut self.film, at)
            .map_err(|e| e.to_string())
    }
}

pub(crate) fn with_warm<T>(
    session: &PreviewSession,
    system: &dyn SystemPort,
    folder: &str,
    f: impl FnOnce(&mut Cached, &ProjectPaths) -> Result<T, String>,
) -> Result<T, String> {
    let paths = ProjectPaths {
        folder: PathBuf::from(folder),
    };
    let saved = saved(&paths);
    session.slot.with(
        |c| reuse(c, folder, saved, &paths),
        || build(folder, saved, &paths, system),
        |c| {
            session
                .webcam
                .store(c.renderer.has_webcam(), Ordering::Relaxed);
            f(c, &paths)
        },
    )
}

pub(crate) fn with_warm_app<T>(
    app: &tauri::AppHandle,
    folder: &str,
    f: impl FnOnce(&mut Cached, &ProjectPaths) -> Result<T, String>,
) -> Result<T, String> {
    use tauri::Manager;
    let session = app.state::<PreviewSession>();
    let platform = app.state::<Arc<Platform>>();
    with_warm(&session, platform.system.as_ref(), folder, f)
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
