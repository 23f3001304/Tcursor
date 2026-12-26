use super::files::{save_sync, settle, sync_log, Inputs};
use crate::session::paths::ProjectPaths;
use crate::session::record::recorder::Running;
use crate::session::sync::SyncLog;
use std::path::PathBuf;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const GAP: Duration = Duration::from_secs(2);
const REST: u32 = 50;

// Writes what a take has so far, again and again, so a crash or a power cut costs seconds and not the
// recording.
pub(crate) struct Keeper {
    stop: Sender<()>,
    thread: JoinHandle<()>,
}

struct SoFar {
    inputs: Inputs,
    sync: SyncLog,
    paths: ProjectPaths,
}

impl Running {
    fn so_far(&self) -> SoFar {
        let (actions, typing) = self.keyboard.so_far();
        SoFar {
            inputs: Inputs {
                events: self.mouse.so_far(),
                actions,
                typing,
                cursor: self.cursor.so_far(),
                screen: self.screen,
                started_unix_ms: self.started_unix_ms,
            },
            sync: sync_log(
                self.video.frame_times(),
                self.events_ms,
                &self.mic_start,
                &self.system_start,
                &self.segments,
            ),
            paths: ProjectPaths {
                folder: PathBuf::from(&self.folder),
            },
        }
    }
}

impl Keeper {
    pub fn start(take: Arc<Mutex<Option<Running>>>, gap: Duration) -> Option<Self> {
        let (stop, stopped) = channel::<()>();
        let work = move || {
            let (mut wait, mut pictures) = (gap, 0);
            while stopped.recv_timeout(wait) == Err(RecvTimeoutError::Timeout) {
                // INVARIANT: only the copying happens under the lock. Pause and Stop wait for it.
                let seen = {
                    let take = take.lock().unwrap_or_else(|e| e.into_inner());
                    take.as_ref().map(Running::so_far)
                };
                let Some(SoFar {
                    inputs,
                    sync,
                    paths,
                }) = seen
                else {
                    return;
                };
                let from = Instant::now();
                let screen = inputs.screen;
                pictures = inputs.save(&paths, pictures);
                save_sync(&paths, &sync, screen);
                settle(&paths);
                wait = gap.max(from.elapsed() * REST);
            }
        };
        let thread = std::thread::Builder::new()
            .name("take-keeper".into())
            .spawn(work)
            .ok()?;
        Some(Self { stop, thread })
    }

    // INVARIANT: Stop calls this before it writes the final files, or an older copy could land on top.
    pub fn stop(self) {
        drop(self.stop);
        let _ = self.thread.join();
    }
}

#[cfg(test)]
#[path = "keeper_tests.rs"]
mod tests;
