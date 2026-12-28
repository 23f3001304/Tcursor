use super::reel::{Picture, Reel};
use super::FPS;
use crate::edit::model::EditDoc;
use crate::export::gpu::frame::{Pixels, Rendered};
use crate::export::pipeline::film_pipes::{ClipDecode, Clock, Pipes};
use crate::export::pipeline::frame_loop::{self, Cancelled, Job, Sink};
use crate::export::preview::compose::{arrive, from_before, hold_left};
use crate::export::preview::draft::DraftView;
use crate::export::preview::film::Film;
use crate::export::preview::{jpeg_encode, PREVIEW_LONG_EDGE};
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use anyhow::Result;
use std::cell::Cell;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use tauri::async_runtime::Sender;

const PACKERS: usize = 4;
// How far past the playhead drawing starts again after it fell behind.
const LEAP: u32 = 10;

// A renderer that stays open between runs: opening it is the slow part.
pub(crate) struct Stage {
    paths: ProjectPaths,
    view: DraftView,
}

struct ToViewer<'a> {
    reel: &'a Reel,
    tx: SyncSender<(u32, Rendered)>,
    from: Cell<u32>,
}

impl Sink for ToViewer<'_> {
    fn send(&self, j: usize, frame: Rendered) -> bool {
        self.tx.send((j as u32, frame)).is_ok()
    }

    fn wants(&self, j: usize) -> bool {
        let (j, at) = (j as u32, self.reel.at());
        if j < at && self.from.get() < at {
            self.from.set(at + LEAP);
        }
        j >= self.from.get()
    }
}

// The picture's number, then the picture.
fn packed(j: u32, frame: Rendered, (w, h): (u32, u32)) -> Picture {
    let jpeg = frame.read(|px| jpeg_encode(px, w, h));
    let jpeg = jpeg.and_then(|j| j).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(jpeg.len() + 4);
    out.extend_from_slice(&j.to_le_bytes());
    out.extend_from_slice(&jpeg);
    Ok(out)
}

// INVARIANT: only the packers hold the receiving end. When the last one leaves, because nobody takes
// pictures any more, the renderer's `send` has to fail instead of waiting for them.
fn pack(rx: Arc<Mutex<Receiver<(u32, Rendered)>>>, tx: Sender<Picture>, dims: (u32, u32)) {
    loop {
        let next = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
        let Ok((j, frame)) = next else { return };
        if tx.blocking_send(packed(j, frame, dims)).is_err() {
            return;
        }
    }
}

impl Stage {
    pub fn open(paths: &ProjectPaths, doc: &EditDoc, system: &dyn SystemPort) -> Result<Stage> {
        Ok(Stage {
            paths: ProjectPaths {
                folder: paths.folder.clone(),
            },
            view: DraftView::open(paths, doc, PREVIEW_LONG_EDGE, system)?,
        })
    }

    pub fn fits(&self, folder: &str, doc: &EditDoc) -> bool {
        self.paths.folder == std::path::Path::new(folder) && self.view.fits(doc)
    }

    pub fn roll(&mut self, doc: &EditDoc, reel: &Reel) -> Result<()> {
        self.view.show(doc);
        let (r, meta) = (&mut self.view.renderer, &self.view.meta);
        r.reset_camera();
        let map = r.time_map().clone();
        let (plan, spans) = (map.frame_plan(FPS as u64), map.clip_spans(FPS as u64));
        let (Some(last), Some(tx)) = (plan.len().checked_sub(1), reel.sender()) else {
            return Ok(());
        };
        let job = Job {
            plan: &plan,
            spans: &spans,
            dec: ClipDecode::of(&self.paths, meta),
            clock: Clock {
                video_start: meta.video_start,
                out_fps: FPS as u64,
            },
            want: Pixels::Bgra,
            from: (reel.from as usize).min(last),
            stop: reel.flag(),
        };
        let first_ms = (job.from as u64 * 1000 / FPS as u64) as u32;
        let mut pipes = Pipes::open(&self.paths, r, meta, &job)?;
        let mut film = Film::of(&self.paths);
        if job.from > 0 && !r.looks_back_at(first_ms).is_empty() {
            arrive(r, meta, &mut film, first_ms);
            r.reset_camera();
        } else {
            r.forget_pasts();
        }
        let dims = (meta.out_w, meta.out_h);
        let (to, rx) = sync_channel(1);
        let rx = Arc::new(Mutex::new(rx));
        let ran = std::thread::scope(|s| {
            for _ in 0..PACKERS {
                let (rx, tx) = (rx.clone(), tx.clone());
                s.spawn(move || pack(rx, tx, dims));
            }
            drop((rx, tx));
            let sink = ToViewer {
                reel,
                tx: to,
                from: Cell::new(0),
            };
            let before = |r: &mut _, pose: &_| {
                hold_left(r, meta, &mut film, pose);
                from_before(r, meta, &mut film, pose)
            };
            frame_loop::run(r, &mut pipes, &job, before, &sink, |_| {})
        });
        let closed = pipes.close();
        match ran {
            Err(e) if e.is::<Cancelled>() => Ok(()),
            Err(e) => Err(e),
            Ok(_) if reel.stopped() => Ok(()),
            Ok(_) => closed.map(|_| ()),
        }
    }
}
