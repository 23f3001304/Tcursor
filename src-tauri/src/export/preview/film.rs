use crate::export::gpu::frame::Pixels;
use crate::export::pipeline::ffio::RawDecoder;
use crate::export::pipeline::one_frame::{frame_or_last, screen_at};
use crate::export::render::{RenderMeta, OUT_FPS};
use crate::session::paths::ProjectPaths;
use anyhow::Result;

#[derive(Clone, Copy, PartialEq)]
enum From {
    Screen,
    Camera,
}

// The recording, one picture at a time. With `room` it keeps the last few, for a view that is asked
// for the same moments again and again.
pub(crate) struct Film {
    paths: ProjectPaths,
    room: usize,
    kept: Vec<((From, u32), Vec<u8>)>,
    camera: bool,
}

impl Film {
    pub fn of(paths: &ProjectPaths) -> Film {
        Film {
            paths: ProjectPaths {
                folder: paths.folder.clone(),
            },
            room: 0,
            kept: Vec::new(),
            camera: true,
        }
    }

    pub fn keeping(self, room: usize) -> Film {
        Film { room, ..self }
    }

    pub fn without_camera(self) -> Film {
        Film {
            camera: false,
            ..self
        }
    }

    pub fn paths(&self) -> &ProjectPaths {
        &self.paths
    }

    pub fn screen(&mut self, meta: &RenderMeta, time_ms: u32, buf: &mut [u8]) -> Result<()> {
        if let Some(px) = self.known((From::Screen, time_ms)) {
            buf.copy_from_slice(px);
            return Ok(());
        }
        screen_at(&self.paths.video(), meta.screen_crop, time_ms, buf)?;
        self.keep((From::Screen, time_ms), buf);
        Ok(())
    }

    fn known(&self, at: (From, u32)) -> Option<&Vec<u8>> {
        self.kept.iter().find(|(k, _)| *k == at).map(|(_, px)| px)
    }

    fn keep(&mut self, at: (From, u32), px: &[u8]) {
        if self.room > 0 {
            if self.kept.len() == self.room {
                self.kept.remove(0);
            }
            self.kept.push((at, px.to_vec()));
        }
    }

    pub fn webcam(&mut self, meta: &RenderMeta, time_ms: u32) -> Option<Vec<u8>> {
        let film = self.paths.webcam();
        if !self.camera || !film.exists() {
            return None;
        }
        if let Some(px) = self.known((From::Camera, time_ms)) {
            return Some(px.clone());
        }
        let dims = (meta.webcam_w, meta.webcam_h);
        let bytes = Pixels::Nv12.bytes(dims.0, dims.1);
        let mut buf = vec![0u8; bytes];
        let open = |ms: u64| {
            RawDecoder::spawn(
                &film,
                OUT_FPS as f64,
                false,
                Some(ms),
                None,
                Some(dims),
                None,
                "nv12",
                bytes,
            )
        };
        let at_ms = meta.video_start + time_ms as u64;
        match frame_or_last(&film, at_ms, &mut buf, open) {
            Ok(true) => {
                self.keep((From::Camera, time_ms), &buf);
                Some(buf)
            }
            Ok(false) => None,
            Err(e) => {
                eprintln!("[PREVIEW] webcam frame at {time_ms}ms: {e}");
                None
            }
        }
    }
}
