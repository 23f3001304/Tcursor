use super::*;
use crate::process::proc::ffcmd;
use std::path::PathBuf;

fn take(name: &str) -> (PathBuf, ProjectPaths) {
    let base = std::env::temp_dir().join(format!("tcursor-recover-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let paths = ProjectPaths::new(&base, "rec-1");
    paths.ensure().unwrap();
    (base, paths)
}

// Three seconds of video in pieces, with its last bytes missing.
fn cut_off_video(video: &Path) {
    let made = ffcmd("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi"])
        .args(["-i", "testsrc2=s=320x180:r=30:d=3", "-c:v", "libx264"])
        .args(["-movflags", "+empty_moov+skip_trailer"])
        .args(["-frag_duration", "500000"])
        .arg(video)
        .status()
        .unwrap();
    assert!(made.success());
    let len = std::fs::metadata(video).unwrap().len();
    let file = std::fs::OpenOptions::new().write(true).open(video);
    file.unwrap().set_len(len - 900).unwrap();
}

fn sync(paths: &ProjectPaths) -> SyncLog {
    SyncLog::load(&paths.sync()).unwrap()
}

#[test]
fn a_take_cut_off_by_a_crash_opens_up_to_its_last_whole_piece() {
    let (base, paths) = take("crash");
    let running = Claim::take(&paths.folder).unwrap();
    cut_off_video(&paths.video());
    let log = SyncLog {
        frames: (0..100).map(|i| 500 + i * 33).collect(),
        ..Default::default()
    };
    log.save(&paths.sync()).unwrap();
    assert!(interrupted(&base).is_empty(), "it is still being recorded");

    drop(running);
    let folder = paths.folder.to_string_lossy().into_owned();
    assert_eq!(interrupted(&base), [folder]);
    let secs = probe_duration(&paths.video()).unwrap();
    assert!((2.0..2.9).contains(&secs), "{secs} s of video");
    let last = *sync(&paths).frames.last().unwrap() as f64 - 500.0;
    let spare = secs * 1000.0 - last;
    assert!((0.0..34.0).contains(&spare), "{spare} ms without a time");
    let read = ffcmd("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(paths.video())
        .args(["-f", "null", "-"])
        .output()
        .unwrap();
    assert!(read.stderr.is_empty(), "the end is still broken");
    assert!(interrupted(&base).is_empty(), "recovered twice");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_take_that_ended_before_anything_was_saved_is_left_alone() {
    let (base, paths) = take("early");
    drop(Claim::take(&paths.folder));
    std::fs::write(paths.video(), b"nothing yet").unwrap();
    assert!(interrupted(&base).is_empty());
    assert!(paths.video().is_file(), "never delete what the user made");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn the_parts_of_a_take_that_was_paused_are_joined() {
    let (base, paths) = take("parts");
    let second = crate::encode::vfr_segments::part_path(&paths.video(), 1);
    cut_off_video(&paths.video());
    cut_off_video(&second);
    std::fs::write(paths.folder.join("video.part2.mp4"), b"just begun").unwrap();
    let log = SyncLog {
        frames: (0..200).map(|i| i * 33).collect(),
        ..Default::default()
    };
    log.save(&paths.sync()).unwrap();
    drop(Claim::take(&paths.folder));
    assert_eq!(interrupted(&base).len(), 1);
    let secs = probe_duration(&paths.video()).unwrap();
    assert!((4.5..5.9).contains(&secs), "{secs} s of video");
    assert!(!second.exists(), "it is in the video now");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_take_that_could_not_be_saved_is_tried_again_at_the_next_start() {
    let (base, paths) = take("again");
    cut_off_video(&paths.video());
    let log = SyncLog {
        frames: (0..100).map(|i| i * 33).collect(),
        ..Default::default()
    };
    log.save(&paths.sync()).unwrap();
    drop(Claim::take(&paths.folder));
    let in_the_way = paths.folder.join("video.joined.mp4");
    std::fs::create_dir(&in_the_way).unwrap();
    assert!(interrupted(&base).is_empty());
    std::fs::remove_dir(&in_the_way).unwrap();
    assert_eq!(interrupted(&base).len(), 1);
    let _ = std::fs::remove_dir_all(&base);
}
