use super::rig::Rig;
use crate::events::model::ScreenInfo;
use crate::export::pipeline::ffio::{probe_duration, probe_frame_count};
use crate::session::paths::ProjectPaths;
use crate::session::project::recover::interrupted;
use crate::session::record::keep::claim::Claim;
use crate::session::record::keep::files::{save_sync, settle};
use crate::session::record::video_sink::copied;
use crate::session::sync::SyncLog;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const FOLDER: &str = "TCURSOR_KILLED_TAKE";
const SCREEN: ScreenInfo = ScreenInfo {
    w: 640,
    h: 360,
    origin_x: 0,
    origin_y: 0,
};

fn kept_ms(paths: &ProjectPaths) -> u64 {
    let sync = SyncLog::load(&paths.sync()).unwrap_or_default();
    match (sync.frames.first(), sync.frames.last()) {
        (Some(a), Some(b)) => b - a,
        _ => 0,
    }
}

// The program that the test below starts, and ends without a word.
#[test]
#[ignore]
fn records_until_it_is_killed() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return;
    };
    let folder = PathBuf::from(folder);
    let paths = ProjectPaths { folder };
    let _claim = Claim::take(&paths.folder).unwrap();
    let rig = Rig::at(paths.video()).unwrap();
    let frame_ts = rig.frame_ts.clone();
    let _recorder = rig.streaming((640, 360));
    let from = Instant::now();
    while from.elapsed() < Duration::from_secs(60) {
        let sync = SyncLog {
            frames: copied(&frame_ts),
            ..Default::default()
        };
        save_sync(&paths, &sync, SCREEN);
        settle(&paths);
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_recording_whose_program_is_killed_opens_afterwards() {
    if Rig::new("killed").is_none() {
        return;
    }
    let base = std::env::temp_dir().join("tcursor-killed");
    let _ = std::fs::remove_dir_all(&base);
    let paths = ProjectPaths::new(&base, "rec-1");
    paths.ensure().unwrap();
    let name = module_path!().split_once("::").unwrap().1;
    let mut program = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact"])
        .arg(format!("{name}::records_until_it_is_killed"))
        .env(FOLDER, &paths.folder)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let from = Instant::now();
    while kept_ms(&paths) < 5000 && from.elapsed() < Duration::from_secs(40) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let running = interrupted(&base);
    program.kill().unwrap();
    program.wait().unwrap();
    assert!(running.is_empty(), "taken from a program still recording");

    let recorded = kept_ms(&paths);
    assert!(recorded >= 5000, "only {recorded} ms were recorded");
    assert!(probe_duration(&paths.video()).unwrap_or(0.0) > 0.0);
    assert_eq!(interrupted(&base).len(), 1);
    let secs = probe_duration(&paths.video()).unwrap();
    let lost = recorded as f64 / 1000.0 - secs;
    assert!(lost < 1.5, "{lost} s of {recorded} ms were lost");
    let pictures = probe_frame_count(&paths.video()).unwrap();
    assert!(pictures as f64 >= secs * 59.0, "{pictures} in {secs} s");
    let _ = std::fs::remove_dir_all(&base);
}
