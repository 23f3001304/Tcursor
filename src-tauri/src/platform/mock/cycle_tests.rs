use super::*;

use std::path::PathBuf;

use crate::session::record::emit::TakeHooks;
use crate::session::record::recorder::{pause_take, resume_take, start_take, Recorder, TakeSpec};
use crate::session::record::recorder_stop::stop_take;

fn recents_path() -> PathBuf {
    dirs_next::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("TCursor")
        .join("recents.json")
}

// INVARIANT: the stop path touches the real recents list, so a test that stops a take holds
// this guard, which lets one such test run at a time and puts the list back byte for byte.
struct RecentsGuard(
    Option<Vec<u8>>,
    #[allow(dead_code)] std::sync::MutexGuard<'static, ()>,
);

impl RecentsGuard {
    fn hold() -> Self {
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        Self(std::fs::read(recents_path()).ok(), turn)
    }
}

impl Drop for RecentsGuard {
    fn drop(&mut self) {
        let _ = match self.0.take() {
            Some(b) => std::fs::write(recents_path(), b),
            None => std::fs::remove_file(recents_path()),
        };
    }
}

#[test]
fn a_take_starts_pauses_resumes_and_stops_against_the_mock() {
    let (platform, calls) = platform();
    let recorder = Recorder::default();
    let base = std::env::temp_dir().join("tcursor-mock-cycle");
    let _recents = RecentsGuard::hold();

    let spec = TakeSpec {
        base: base.clone(),
        project_name: "take".into(),
        mic_id: None,
        target_id: None,
        system_audio: false,
        game_mode: false,
    };
    let folder = start_take(spec, TakeHooks::silent(), &platform, &recorder).expect("start");
    assert!(recorder.is_recording());
    assert_eq!(
        start_take(
            TakeSpec {
                base: base.clone(),
                project_name: "second".into(),
                mic_id: None,
                target_id: None,
                system_audio: false,
                game_mode: false,
            },
            TakeHooks::silent(),
            &platform,
            &recorder,
        ),
        Err("already recording".into()),
    );

    pause_take(&recorder).expect("pause");
    assert!(recorder.is_recording());
    resume_take(&recorder).expect("resume");

    let done = stop_take(&recorder, &|| {}).expect("stop");
    assert_eq!(done.frames, 2);
    assert_eq!(done.folder, folder);
    assert!(!recorder.is_busy());
    assert_eq!(pause_take(&recorder), Err("not recording".into()));

    let seen = calls.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(
        seen,
        vec![
            "pointer",
            "hotkeys",
            "cursor_shapes",
            "start:primary",
            "stop"
        ],
    );

    let folder = PathBuf::from(&folder);
    for name in ["events.json", "sync.json", "project.tcursor"] {
        assert!(folder.join(name).is_file(), "{name} was not written");
    }
    let _ = std::fs::remove_dir_all(&base);
}

struct NoCapture;

impl CapturePort for NoCapture {
    fn list_targets(&self) -> Vec<CaptureTarget> {
        Vec::new()
    }

    fn bounds(&self, _target: &TargetId) -> CaptureGeometry {
        GEOMETRY
    }

    fn start(&self, _req: CaptureRequest) -> Result<(Box<dyn VideoSink>, CaptureGeometry), String> {
        Err("that window is gone".into())
    }
}

#[test]
fn a_capture_that_cannot_start_returns_even_with_the_mic_on() {
    let (tx, rx) = std::sync::mpsc::channel();
    let base = std::env::temp_dir().join("tcursor-mock-no-capture");
    let dir = base.clone();
    std::thread::spawn(move || {
        let (mut platform, _) = platform();
        platform.capture = Box::new(NoCapture);
        let spec = TakeSpec {
            base: dir,
            project_name: "take".into(),
            mic_id: Some("no such microphone".into()),
            target_id: Some("window:0x1".into()),
            system_audio: true,
            game_mode: false,
        };
        let recorder = Recorder::default();
        let out = start_take(spec, TakeHooks::silent(), &platform, &recorder);
        let _ = tx.send((out, recorder.is_busy()));
    });
    let (out, busy) = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("start_recording never came back");
    let _ = std::fs::remove_dir_all(&base);
    assert_eq!(out, Err("that window is gone".into()));
    assert!(!busy);
}

struct SlowSink(CaptureRequest);

impl VideoSink for SlowSink {
    fn frame_times(&self) -> Vec<u64> {
        Vec::new()
    }

    fn switch(&mut self, _r: CaptureRequest) -> Result<(), String> {
        Ok(())
    }

    fn stop(self: Box<Self>) -> VideoStopped {
        let stamp = || self.0.totals.stamp_ms(self.0.clock.now_ms());
        let first = stamp();
        std::thread::sleep(std::time::Duration::from_millis(60));
        VideoStopped {
            frames: 2,
            frame_ts: vec![first, stamp()],
            error: None,
        }
    }

    fn supports_switch(&self) -> bool {
        false
    }
}

struct SlowCapture;

impl CapturePort for SlowCapture {
    fn list_targets(&self) -> Vec<CaptureTarget> {
        Vec::new()
    }

    fn bounds(&self, _target: &TargetId) -> CaptureGeometry {
        GEOMETRY
    }

    fn start(&self, req: CaptureRequest) -> Result<(Box<dyn VideoSink>, CaptureGeometry), String> {
        Ok((Box::new(SlowSink(req)), GEOMETRY))
    }
}

#[test]
fn the_recording_clock_stops_at_the_stop_button() {
    let _recents = RecentsGuard::hold();
    let (mut platform, _) = platform();
    platform.capture = Box::new(SlowCapture);
    let recorder = Recorder::default();
    let base = std::env::temp_dir().join("tcursor-mock-stop-clock");
    let spec = TakeSpec {
        base: base.clone(),
        project_name: "take".into(),
        mic_id: None,
        target_id: None,
        system_audio: false,
        game_mode: false,
    };
    let folder = start_take(spec, TakeHooks::silent(), &platform, &recorder).expect("start");
    std::thread::sleep(std::time::Duration::from_millis(20));
    stop_take(&recorder, &|| {}).expect("stop");
    let sync = crate::session::sync::SyncLog::load(&PathBuf::from(folder).join("sync.json"));
    let _ = std::fs::remove_dir_all(&base);
    let frames = sync.expect("sync.json").frames;
    assert_eq!(
        frames[0], frames[1],
        "the take kept growing while it was being saved"
    );
}
