use crate::actions::model::{ActionEvent, ActionLog};
use crate::events::model::{EventLog, MouseEvent, ScreenInfo};
use crate::events::track::cursortracker::CursorSamples;
use crate::events::track::cursortype::CursorTrack;
use crate::events::track::typing::TypingLog;
use crate::process::replace::replace;
use crate::session::paths::ProjectPaths;
use crate::session::project::manifest::ProjectManifest;
use crate::session::record::segments::SharedSegments;
use crate::session::sync::SyncLog;
use std::fs::OpenOptions;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct Inputs {
    pub events: Vec<MouseEvent>,
    pub actions: Vec<ActionEvent>,
    pub typing: Vec<u32>,
    pub cursor: CursorSamples,
    pub screen: ScreenInfo,
    pub started_unix_ms: u64,
}

fn report(what: &str, saved: io::Result<()>) {
    if let Err(e) = saved {
        eprintln!("{what} could not be saved: {e}");
    }
}

impl Inputs {
    // `pictures` of the cursor's pictures are on the disk already; returns how many are now.
    pub fn save(self, paths: &ProjectPaths, pictures: usize) -> usize {
        let log = EventLog {
            started_unix_ms: self.started_unix_ms,
            screen: self.screen,
            events: self.events,
        };
        report("events", replace(&paths.events(), |p| log.save(p)));
        let actions = ActionLog {
            actions: self.actions,
        };
        report("actions", replace(&paths.actions(), |p| actions.save(p)));
        let typing = TypingLog { ms: self.typing };
        report("typing", replace(&paths.typing(), |p| typing.save(p)));
        let (samples, layer) = self.cursor;
        let track = CursorTrack { samples };
        report("cursor", replace(&paths.cursor(), |p| track.save(p)));
        match layer.save_from(paths, pictures) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("cursor pictures could not be saved: {e}");
                pictures
            }
        }
    }
}

// Windows keeps the newest part of a growing file in memory, where a power cut would lose it.
pub fn settle(paths: &ProjectPaths) {
    let Ok(files) = std::fs::read_dir(&paths.folder) else {
        return;
    };
    for file in files.flatten().map(|f| f.path()) {
        let kind = file.extension().and_then(|e| e.to_str());
        if matches!(kind, Some("mp4" | "wav" | "webm")) {
            let open = OpenOptions::new().write(true).open(&file);
            report("a growing file", open.and_then(|f| f.sync_all()));
        }
    }
}

pub fn sync_log(
    frames: Vec<u64>,
    events_ms: u64,
    mic: &AtomicU64,
    system: &AtomicU64,
    segments: &SharedSegments,
) -> SyncLog {
    let heard = |at: &AtomicU64| Some(at.load(Ordering::SeqCst)).filter(|ms| *ms > 0);
    let mut segments = segments.lock().unwrap_or_else(|e| e.into_inner()).clone();
    segments.settle_mic();
    SyncLog {
        frames,
        events_ms,
        mic_ms: heard(mic),
        system_ms: heard(system),
        mic_segments: segments.mic,
        webcam_segments: segments.webcam,
        display_switches: segments.displays,
    }
}

pub fn save_sync(paths: &ProjectPaths, sync: &SyncLog, screen: ScreenInfo) {
    report("sync", replace(&paths.sync(), |p| sync.save(p)));
    let manifest = ProjectManifest::new(screen.w, screen.h);
    report("project", replace(&paths.manifest(), |p| manifest.save(p)));
}
