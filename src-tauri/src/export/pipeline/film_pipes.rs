use crate::export::pipeline::bg_pipe::BgPipe;
use crate::export::pipeline::frame_loop::Job;
use crate::export::pipeline::{webcam_warning, ScreenPipe, WebcamPipe};
use crate::export::render::{FrameRenderer, RenderMeta};
use crate::export::scene::background::video_source;
use crate::session::paths::ProjectPaths;
use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};

const DEPTH: usize = 6;

// A picture of an earlier clip or span, by its number, that is still blending out.
pub type Held = Option<(usize, Vec<u8>)>;

pub struct Pipes {
    pub spipe: ScreenPipe,
    pub wpipe: Option<WebcamPipe>,
    pub bgpipe: Option<BgPipe>,
    pub last_webcam: Option<Vec<u8>>,
    pub wc_fail: Option<String>,
    pub wc_frames: u64,
    pub held: Held,
    pub clip_held: Held,
}

impl Pipes {
    // Ready to show frame `from` of the plan next.
    pub fn open(
        paths: &ProjectPaths,
        r: &FrameRenderer,
        meta: &RenderMeta,
        job: &Job,
    ) -> Result<Pipes> {
        let (dec, clock) = (&job.dec, &job.clock);
        let seek = job.seek_ms();
        let spipe = dec.screen(clock, seek)?;
        let at = clock.video_start + seek.unwrap_or(0);
        let wpipe = dec
            .webcam
            .as_ref()
            .map(|p| dec.camera(p, clock, at))
            .transpose()?;
        let bgpipe = video_source(r.background(), &paths.folder).and_then(|src| {
            let dim = r.background().dim_clamped();
            let from = job.from as u64 * 1000 / clock.out_fps;
            BgPipe::open(
                &src,
                (meta.out_w, meta.out_h),
                dim,
                DEPTH,
                clock.out_fps,
                from,
            )
            .map_err(|e| eprintln!("[EXPORT] background video: {e} - using its still first frame"))
            .ok()
        });
        Ok(Pipes {
            spipe,
            wpipe,
            bgpipe,
            last_webcam: None,
            wc_fail: None,
            wc_frames: 0,
            held: None,
            clip_held: None,
        })
    }

    pub fn advance(&mut self, video: &Path) -> Result<()> {
        self.spipe.next()?.ok_or_else(|| {
            anyhow!(
                "screen decode produced no frames from {:?} - the recording's video is unreadable",
                video
            )
        })?;
        if let Some(w) = &mut self.wpipe {
            match w.next() {
                Ok(Some(next)) => {
                    if let Some(old) = self.last_webcam.take() {
                        w.recycle(old);
                    }
                    self.last_webcam = Some(next);
                    self.wc_frames += 1;
                }
                Ok(None) => {}
                Err(e) => {
                    if self.wc_fail.is_none() {
                        self.wc_fail = Some(e.to_string());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn feed_bg(&mut self, r: &mut FrameRenderer) {
        if self.bgpipe.as_mut().is_some_and(|b| !b.feed(r)) {
            if let Some(e) = self.bgpipe.take().and_then(|b| b.join().err()) {
                eprintln!("[EXPORT] background video ended early ({e}) - frozen on its last frame from here on");
            }
        }
    }

    // Stops the decoders. What it returns is what the viewer should know about the webcam.
    pub fn close(self) -> Result<Option<String>> {
        let had_webcam = self.wpipe.is_some();
        self.spipe.join()?;
        if let Some(e) = self.bgpipe.and_then(|b| b.join().err()) {
            eprintln!("[EXPORT] background video: {e}");
        }
        let ended = self.wpipe.and_then(|w| w.join().err());
        let fail = self.wc_fail.or(ended.map(|e| e.to_string()));
        Ok(webcam_warning(had_webcam, fail.as_deref(), self.wc_frames))
    }

    pub fn latch_clip(&mut self, prev_clip: usize) {
        self.clip_held = self.spipe.held().map(|b| (prev_clip, b.to_vec()));
    }

    // INVARIANT: decoding starts ahead of `first_k`. A seek begins with the first picture AFTER the
    // instant, while the frame on screen at that instant is the last one before it.
    pub fn rewind(&mut self, d: &ClipDecode, clock: &Clock, first_k: u64) -> Result<u64> {
        let from = clock.run_up(first_k);
        let seek = from * 1000 / clock.out_fps;
        let next = d.screen(clock, Some(seek))?;
        std::mem::replace(&mut self.spipe, next).join()?;
        self.rewind_webcam(d, clock, seek);
        Ok(from)
    }

    fn rewind_webcam(&mut self, d: &ClipDecode, clock: &Clock, seek: u64) {
        let Some(old) = self.wpipe.take() else {
            return;
        };
        if let Some(p) = &d.webcam {
            match d.camera(p, clock, clock.video_start + seek) {
                Ok(w) => self.wpipe = Some(w),
                Err(e) => {
                    self.wc_fail.get_or_insert_with(|| e.to_string());
                }
            }
        }
        if let Err(e) = old.join() {
            self.wc_fail.get_or_insert_with(|| e.to_string());
        }
    }
}

pub struct Clock {
    pub video_start: u64,
    pub out_fps: u64,
}

impl Clock {
    pub fn run_up(&self, first_k: u64) -> u64 {
        first_k.saturating_sub(self.out_fps / 2)
    }
}

pub struct ClipDecode {
    pub video: PathBuf,
    pub webcam: Option<PathBuf>,
    pub screen_bytes: usize,
    pub screen_crop: Option<(u32, u32)>,
    pub wc_dims: (u32, u32),
}

impl ClipDecode {
    pub fn of(paths: &ProjectPaths, meta: &RenderMeta) -> ClipDecode {
        ClipDecode {
            video: paths.video(),
            webcam: paths.webcam().exists().then(|| paths.webcam()),
            screen_bytes: meta.screen_bytes,
            screen_crop: meta.screen_crop,
            wc_dims: (meta.webcam_w, meta.webcam_h),
        }
    }

    pub fn screen(&self, clock: &Clock, seek: Option<u64>) -> Result<ScreenPipe> {
        let (bytes, crop) = (self.screen_bytes, self.screen_crop);
        ScreenPipe::spawn(&self.video, bytes, crop, None, DEPTH, clock.out_fps, seek)
    }

    pub fn camera(&self, film: &Path, clock: &Clock, at: u64) -> Result<WebcamPipe> {
        WebcamPipe::spawn(film, at, self.wc_dims, DEPTH, clock.out_fps)
    }
}
