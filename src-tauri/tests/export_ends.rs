use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use cursor_zoom_lib::edit::clip::Clip;
use cursor_zoom_lib::edit::seed::load_or_seed;
use cursor_zoom_lib::export::pipeline::exporter::{export, Cancelled};
use cursor_zoom_lib::export::settings::ExportSettings;
use cursor_zoom_lib::session::paths::ProjectPaths;

fn ffmpeg(args: &[&str]) -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args);
    c
}

// Three seconds of two pictures a second, each a level brighter than the one before.
fn stairs(name: &str) -> Option<ProjectPaths> {
    let folder = std::env::temp_dir().join(format!("tcursor_ends_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).ok()?;
    let made = ffmpeg(&["-f", "lavfi", "-i", "color=c=black:s=640x360:r=2:d=3"])
        .args(["-vf", "geq=lum='30+30*N':cb=128:cr=128"])
        .args(["-c:v", "libx264", "-qp", "0", "-pix_fmt", "yuv420p"])
        .arg(folder.join("video.mp4"))
        .status()
        .is_ok_and(|s| s.success());
    if !made {
        eprintln!("export_ends: ffmpeg is not on PATH; skipping");
        return None;
    }
    let events =
        r#"{"started_unix_ms":0,"screen":{"w":640,"h":360,"origin_x":0,"origin_y":0},"events":[]}"#;
    std::fs::write(folder.join("events.json"), events).ok()?;
    Some(ProjectPaths { folder })
}

fn unfinished(folder: &Path) -> Vec<String> {
    std::fs::read_dir(folder)
        .expect("the project folder")
        .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.starts_with("tmp_") || n.starts_with(".part"))
        .collect()
}

// The brightness of the middle of the exported picture at `ms`.
fn level_at(folder: &Path, ms: u32) -> i32 {
    let at = format!("{:.3}", ms as f64 / 1000.0);
    let out = ffmpeg(&["-ss", &at, "-i"])
        .arg(folder.join("final.mp4"))
        .args(["-frames:v", "1", "-vf", "crop=32:32,format=gray"])
        .args(["-f", "rawvideo", "-"])
        .output()
        .expect("ffmpeg");
    let sum: i32 = out.stdout.iter().map(|&v| v as i32).sum();
    sum / out.stdout.len().max(1) as i32
}

// A web player can start an mp4 before it has all of it when its index comes before its pictures.
fn starts_at_once(folder: &Path) -> bool {
    let bytes = std::fs::read(folder.join("final.mp4")).expect("final.mp4");
    let at = |name: &[u8]| bytes.windows(4).position(|w| w == name);
    at(b"moov") < at(b"mdat")
}

#[test]
fn a_cancelled_export_leaves_the_last_good_one_and_nothing_half_made() {
    let Some(paths) = stairs("cancel") else {
        return;
    };
    let last = paths.folder.join("final.mp4");
    std::fs::write(&last, b"the last good one").unwrap();
    let platform = cursor_zoom_lib::platform::current();
    let stop = AtomicBool::new(false);
    let ended = export(
        &paths,
        ExportSettings::default(),
        platform.system.as_ref(),
        &stop,
        |pct| stop.store(pct >= 10, Ordering::SeqCst),
    );
    assert!(ended.expect_err("cancelled").is::<Cancelled>());
    assert_eq!(std::fs::read(&last).unwrap(), b"the last good one");
    assert_eq!(unfinished(&paths.folder), Vec::<String>::new());
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn a_clip_moved_later_opens_on_the_picture_that_was_on_screen() {
    let Some(paths) = stairs("rewind") else {
        return;
    };
    let mut doc = load_or_seed(&paths);
    let clip = |id: &str, src_in_ms, src_out_ms| Clip {
        id: id.into(),
        src_in_ms,
        src_out_ms,
        transition_in_ms: 0,
    };
    doc.clips = vec![clip("cl1", 2000, 2400), clip("cl2", 800, 1600)];
    doc.save(&paths.edit()).expect("save edit.json");
    let platform = cursor_zoom_lib::platform::current();
    let system = platform.system.as_ref();
    let settings = ExportSettings::default();
    export(&paths, settings, system, &Default::default(), |_| {}).expect("export");
    let seen = [100, 450, 550, 700, 1100].map(|ms| level_at(&paths.folder, ms));
    let (first, held, next) = (seen[0], seen[1], seen[3]);
    assert!(
        (seen[2] - held).abs() < 4,
        "one picture until 600 ms: {seen:?}"
    );
    assert!(next > held + 20 && first > next + 20, "{seen:?}");
    assert!((seen[4] - next).abs() > 20, "{seen:?}");
    assert!(starts_at_once(&paths.folder));
    assert_eq!(unfinished(&paths.folder), Vec::<String>::new());
    let _ = std::fs::remove_dir_all(&paths.folder);
}
