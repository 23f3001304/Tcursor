use crate::encode::export_sink::ExportSink;
use crate::export::gpu::frame::Rendered;
use crate::export::pipeline::frame_loop::Sink;
use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;

// An unfinished video. It never outlives the export that was writing it.
pub(super) struct Draft(pub PathBuf);

impl Draft {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).ok();
    }
}

// The thread that hands finished pictures to the encoder. Dropping it before `finish` throws the
// pictures it still has away and stops the encoder.
pub(super) struct Encoder {
    tx: Option<SyncSender<Rendered>>,
    dropped: Arc<AtomicBool>,
    thread: Option<JoinHandle<Result<()>>>,
}

impl Encoder {
    pub fn start(mut sink: ExportSink) -> Self {
        let (tx, rx) = sync_channel::<Rendered>(2);
        let dropped = Arc::new(AtomicBool::new(false));
        let gone = dropped.clone();
        let thread = std::thread::spawn(move || -> Result<()> {
            for frame in rx {
                if gone.load(Ordering::Relaxed) {
                    return Ok(());
                }
                frame.read(|px| sink.push(px))??;
            }
            match gone.load(Ordering::Relaxed) {
                true => Ok(()),
                false => sink.finish(),
            }
        });
        Self {
            tx: Some(tx),
            dropped,
            thread: Some(thread),
        }
    }

    pub fn finish(mut self) -> Result<()> {
        self.tx = None;
        match self.thread.take().map(JoinHandle::join) {
            Some(Ok(done)) => done,
            _ => Err(anyhow!("the encoder thread panicked")),
        }
    }
}

impl Sink for Encoder {
    // False once the encoder has stopped. `finish` says why.
    fn send(&self, _j: usize, frame: Rendered) -> bool {
        self.tx.as_ref().is_some_and(|tx| tx.send(frame).is_ok())
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Relaxed);
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
