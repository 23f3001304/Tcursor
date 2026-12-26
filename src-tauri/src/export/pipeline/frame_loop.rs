use super::{exporter_report, Cancelled};
use crate::export::gpu::frame::Pixels;
use crate::export::pipeline::bg_pipe::BgPipe;
use crate::export::pipeline::encoder::Encoder;
use crate::export::pipeline::plan_walk::{join_at, PlanCursor};
use crate::export::pipeline::{webcam_warning, ScreenPipe, WebcamPipe};
use crate::export::remap::ClipSpan;
use crate::export::render::{FrameRenderer, Shot};
use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub(super) struct Pipes {
    pub spipe: ScreenPipe,
    pub wpipe: Option<WebcamPipe>,
    pub bgpipe: Option<BgPipe>,
    pub last_webcam: Option<Vec<u8>>,
    pub wc_fail: Option<String>,
    pub wc_frames: u64,
    pub held: Option<(usize, Vec<u8>)>,
    pub clip_held: Option<(usize, Vec<u8>)>,
}

#[derive(Default)]
pub(super) struct Timing {
    pub dec: u128,
    pub comp: u128,
    pub send: u128,
}

impl Pipes {
    fn advance(&mut self, video: &Path) -> Result<()> {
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

    fn feed_bg(&mut self, r: &mut FrameRenderer) {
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

    fn latch_clip(&mut self, prev_clip: usize) {
        self.clip_held = self.spipe.held().map(|b| (prev_clip, b.to_vec()));
    }

    // INVARIANT: decoding starts ahead of `first_k`. A seek begins with the first picture AFTER the
    // instant, while the frame on screen at that instant is the last one before it.
    fn rewind(&mut self, d: &ClipDecode, clock: &Clock, first_k: u64) -> Result<u64> {
        let from = first_k.saturating_sub(clock.out_fps / 2);
        let seek = from * 1000 / clock.out_fps;
        let next = ScreenPipe::spawn(
            &d.video,
            d.screen_bytes,
            d.screen_crop,
            None,
            d.depth,
            clock.out_fps,
            Some(seek),
        )?;
        std::mem::replace(&mut self.spipe, next).join()?;
        self.rewind_webcam(d, clock, seek);
        Ok(from)
    }

    fn rewind_webcam(&mut self, d: &ClipDecode, clock: &Clock, seek: u64) {
        let Some(old) = self.wpipe.take() else {
            return;
        };
        if let Some(p) = &d.webcam {
            match WebcamPipe::spawn(
                p,
                clock.video_start + seek,
                d.wc_dims,
                d.depth,
                clock.out_fps,
            ) {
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

pub(super) struct Clock {
    pub video_start: u64,
    pub out_fps: u64,
}

pub(super) struct ClipDecode {
    pub video: PathBuf,
    pub webcam: Option<PathBuf>,
    pub screen_bytes: usize,
    pub screen_crop: Option<(u32, u32)>,
    pub wc_dims: (u32, u32),
    pub depth: usize,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    r: &mut FrameRenderer,
    pipes: &mut Pipes,
    plan: &[u64],
    spans: &[ClipSpan],
    dec: &ClipDecode,
    video: &Path,
    clock: &Clock,
    want: Pixels,
    encoder: &Encoder,
    stop: &AtomicBool,
    on_progress: &impl Fn(u8),
) -> Result<(u64, Timing)> {
    let Clock {
        video_start,
        out_fps,
    } = *clock;
    let (mut timing, start) = (Timing::default(), Instant::now());
    let (mut cursor, total, mut last_pct, mut sent) = (
        PlanCursor::new(plan.to_vec()),
        plan.len() as u64,
        u8::MAX,
        0u64,
    );
    let mut failed: Option<anyhow::Error> = None;
    r.walk_plan(
        video_start,
        out_fps,
        plan,
        plan.len(),
        1000.0 / out_fps as f32,
        |r, j, _k, pose| {
            if stop.load(Ordering::Relaxed) {
                failed = Some(Cancelled.into());
                return false;
            }
            if let Some(join) = join_at(spans, plan, j) {
                pipes.latch_clip(join.prev_clip);
                if join.respawn {
                    match pipes.rewind(dec, clock, join.first_k) {
                        Ok(from) => cursor.rebase(from),
                        Err(e) => {
                            failed = Some(e);
                            return false;
                        }
                    }
                }
            }
            let step = cursor
                .next()
                .expect("the plan cursor and the walk cover the same frames");
            let d0 = Instant::now();
            for _ in 0..step.decodes_needed {
                if let Err(e) = pipes.advance(video) {
                    failed = Some(e);
                    return false;
                }
            }
            pipes.feed_bg(r);
            timing.dec += d0.elapsed().as_micros();
            let c0 = Instant::now();
            let Pipes {
                spipe,
                clip_held,
                last_webcam,
                held,
                ..
            } = &mut *pipes;
            let Some(screen) = spipe.held() else {
                failed = Some(anyhow!("no screen frame held at output frame {j}"));
                return false;
            };
            let latched = match (pose.clip_mix, clip_held.as_ref()) {
                (Some(m), Some((c, prev))) if *c == m.prev_clip => Some(prev.as_slice()),
                _ => None,
            };
            let prev = pose
                .mix
                .as_ref()
                .and_then(|m| held.as_ref().filter(|(i, _)| *i == m.prev_span))
                .map(|(_, b)| b.as_slice());
            let to_hold = pose.hold.map(|i| (i, screen.to_vec()));
            let shot = Shot {
                screen,
                held: prev,
                latched,
                webcam: last_webcam.as_deref(),
            };
            let frame = match r.render_at(pose, shot, want) {
                Ok(f) => f,
                Err(e) => {
                    failed = Some(e);
                    return false;
                }
            };
            if let Some(h) = to_hold {
                *held = Some(h);
            }
            timing.comp += c0.elapsed().as_micros();
            let s0 = Instant::now();
            let ok = encoder.send(frame);
            timing.send += s0.elapsed().as_micros();
            if !ok {
                return false;
            }
            sent += 1;
            last_pct =
                exporter_report::tick_progress(j as u64 + 1, total, last_pct, start, on_progress);
            true
        },
    );
    match failed {
        Some(e) => Err(e),
        None => Ok((sent, timing)),
    }
}
