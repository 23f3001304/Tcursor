use super::FPS;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use tauri::async_runtime::{channel, Mutex, Receiver, Sender};

// Pictures that wait for the stage to fetch them. The stage keeps its own supply on top of these.
const READY: usize = 3;

pub(crate) type Picture = Result<Vec<u8>, String>;

pub(crate) fn frame_of(out_ms: u32) -> u32 {
    (out_ms as u64 * FPS as u64 / 1000) as u32
}

// One run of pictures, from one moment on. The stage pulls them, so it is the stage that sets the pace.
pub(crate) struct Reel {
    pub id: u64,
    pub from: u32,
    at: AtomicU32,
    stop: AtomicBool,
    tx: std::sync::Mutex<Option<Sender<Picture>>>,
    rx: Mutex<Receiver<Picture>>,
}

impl Reel {
    pub fn new(id: u64, out_ms: u32) -> Reel {
        let (tx, rx) = channel(READY);
        Reel {
            id,
            from: frame_of(out_ms),
            at: AtomicU32::new(frame_of(out_ms)),
            stop: AtomicBool::new(false),
            tx: std::sync::Mutex::new(Some(tx)),
            rx: Mutex::new(rx),
        }
    }

    pub fn sender(&self) -> Option<Sender<Picture>> {
        self.tx.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn end(&self, how: Result<(), String>) {
        let tx = self.tx.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let (Some(tx), Err(e)) = (tx, how) {
            let _ = tx.blocking_send(Err(e));
        }
    }

    // The frame the viewer is looking at.
    pub fn at(&self) -> u32 {
        self.at.load(Ordering::Relaxed)
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    pub fn flag(&self) -> &AtomicBool {
        &self.stop
    }

    pub async fn next(&self, out_ms: u32) -> Result<Option<Vec<u8>>, String> {
        self.at.store(frame_of(out_ms), Ordering::Relaxed);
        self.rx.lock().await.recv().await.transpose()
    }

    // INVARIANT: the flag goes up before the wait for the lock. Someone may be holding it while
    // waiting for a picture, and only the end of the drawing lets go of them.
    pub async fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        self.rx.lock().await.close();
    }
}
