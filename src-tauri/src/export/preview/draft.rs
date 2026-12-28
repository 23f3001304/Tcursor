use super::compose::{composite_from, PreviewAt};
use super::film::Film;
use crate::edit::model::{EditDoc, Zoom, ZoomTarget};
use crate::export::render::{FrameRenderer, RenderMeta};
use crate::export::settings::Resolution;
use crate::export::types::Layout;
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use anyhow::Result;

const FPS: u32 = 60;
const KEPT: usize = 6;
const MOVING_MS: u32 = 1000;

pub struct DraftView {
    film: Film,
    shown: EditDoc,
    pub(crate) renderer: FrameRenderer,
    pub(crate) meta: RenderMeta,
}

impl DraftView {
    pub fn open(
        paths: &ProjectPaths,
        doc: &EditDoc,
        long_edge: u32,
        system: &dyn SystemPort,
    ) -> Result<Self> {
        let (renderer, meta) = FrameRenderer::for_doc(
            paths,
            doc,
            Layout::default(),
            FPS,
            Resolution::Source,
            Some(long_edge),
            system,
        )?;
        Ok(Self {
            film: Film::of(paths).keeping(KEPT),
            shown: doc.clone(),
            renderer,
            meta,
        })
    }

    pub fn without_camera(self) -> Self {
        Self {
            film: self.film.without_camera(),
            ..self
        }
    }

    // The settings that only a new renderer takes in: see `Built` in `session.rs`.
    pub fn fits(&self, doc: &EditDoc) -> bool {
        let of = |d: &EditDoc| {
            let c = &d.settings.cursor;
            (d.aspect, c.style, c.pack.clone(), d.settings.ui.theme)
        };
        of(&self.shown) == of(doc)
    }

    pub fn show(&mut self, doc: &EditDoc) {
        if self.shown != *doc {
            self.renderer.show_doc(self.film.paths(), doc);
            self.shown = doc.clone();
        }
    }

    // The camera is on its way at this moment, or stands still in the whole film. For a picture of an effect that
    // shows what was there before: without any movement there would be nothing to see.
    pub fn moving(&mut self, out_ms: Option<u32>) {
        if out_ms.is_none() && self.shown.zooms.is_empty() {
            return;
        }
        let map = self.renderer.time_map();
        let zoom = out_ms.map(|ms| Zoom {
            id: "z0".into(),
            start_ms: map.clip_of(ms).saturating_sub(MOVING_MS * 3 / 5),
            end_ms: map.clip_of(ms) + 2 * MOVING_MS,
            target: ZoomTarget::Fixed { x: 0.36, y: 0.34 },
            scale: 1.45,
            easing: "linear".into(),
            zoom_in_ms: MOVING_MS,
            zoom_out_ms: MOVING_MS,
            layer: 0,
            cam_action: None,
            smart_typing: false,
            easing_out: None,
        });
        let mut doc = self.shown.clone();
        doc.zooms = zoom.into_iter().collect();
        self.show(&doc);
    }

    pub fn size(&self) -> (u32, u32) {
        (self.meta.out_w, self.meta.out_h)
    }

    // Where the recorded picture lies in the finished one before any zoom, as parts of it.
    pub fn window(&self, out_ms: u32) -> [f32; 4] {
        let r = self.renderer.window_at(out_ms);
        let (w, h) = (self.meta.out_w as f32, self.meta.out_h as f32);
        [r.x / w, r.y / h, r.w / w, r.h / h]
    }

    pub fn frame(&mut self, out_ms: u32) -> Result<Vec<u8>> {
        let at = PreviewAt::Out(out_ms);
        composite_from(&mut self.renderer, &self.meta, &mut self.film, at)
    }
}
