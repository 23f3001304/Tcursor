use super::*;
use crate::events::model::{EventLog, ScreenInfo};
use crate::session::sync::SyncLog;

#[test]
fn a_thumb_spec_clamps_its_count_and_rounds_its_height_down_to_even() {
    assert_eq!(
        thumbs_spec(9, 80, 60_000),
        (9, 80, "thumbs_9_80".to_string())
    );
    assert_eq!(thumbs_spec(2, 80, 60_000).0, 8);
    assert_eq!(thumbs_spec(999, 80, 60_000).0, 120);
    assert_eq!(thumbs_spec(9, 81, 60_000).1, 80);
    assert_eq!(thumbs_spec(9, 4, 60_000).1, 16);
    assert_eq!(thumbs_spec(9, 9999, 60_000).1, 240);
}

#[test]
fn a_count_of_zero_is_one_frame_every_two_seconds_within_12_and_120() {
    let count = |clip_ms| thumbs_spec(COUNT_BY_LENGTH, FILMSTRIP_HEIGHT, clip_ms).0;
    assert_eq!(
        [0, 5_000, 24_000, 60_000, 61_500, 240_000, 3_600_000].map(count),
        [12, 12, 12, 30, 31, 120, 120]
    );
    assert_eq!(
        thumbs_spec(COUNT_BY_LENGTH, FILMSTRIP_HEIGHT, 60_000).2,
        thumbs_spec(30, FILMSTRIP_HEIGHT, 60_000).2,
        "the folder is named after the count that was chosen"
    );
}

#[test]
fn a_strip_that_came_out_short_is_filled_with_its_last_frame() {
    let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(fill_to(names(&["a", "b"]), 4), names(&["a", "b", "b", "b"]));
    assert_eq!(fill_to(names(&["a", "b"]), 2), names(&["a", "b"]));
    assert!(fill_to(vec![], 4).is_empty());
}

fn project_with_proxy(name: &str, clip_ms: u32, key_every: u32) -> Option<ProjectPaths> {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_thumbs_{name}")),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let screen = ScreenInfo {
        w: 320,
        h: 180,
        origin_x: 0,
        origin_y: 0,
    };
    EventLog {
        started_unix_ms: 0,
        screen,
        events: vec![],
    }
    .save(&paths.events())
    .unwrap();
    SyncLog {
        frames: vec![0, clip_ms as u64],
        ..Default::default()
    }
    .save(&paths.sync())
    .unwrap();
    let half = clip_ms as f32 / 2000.0;
    let made = ffcmd_bg("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!(
            "color=c=black:s=320x180:r=30:d={half}[a];color=c=white:s=320x180:r=30:d={half}[b];\
             [a][b]concat"
        ))
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-sc_threshold"])
        .args(["0", "-pix_fmt", "yuv420p", "-g", &key_every.to_string()])
        .arg(paths.folder.join("preview_720_rt.mp4"))
        .status();
    match made {
        Ok(s) => {
            assert!(s.success());
            Some(paths)
        }
        Err(_) => {
            eprintln!("SKIPPED: no ffmpeg on PATH");
            None
        }
    }
}

#[test]
fn thumbs_map_evenly_onto_time_even_when_key_frames_are_far_apart() {
    for (name, key_every) in [("dense", 30), ("sparse", 150)] {
        let Some(paths) = project_with_proxy(name, 20_000, key_every) else {
            return;
        };
        let folder = paths.folder.to_string_lossy().into_owned();
        let got = ensure_thumbs_blocking(folder, COUNT_BY_LENGTH, FILMSTRIP_HEIGHT).unwrap();
        assert_eq!(got.len(), 12);
        assert!(got[0].contains("thumbs_12_80"));
        let bytes: Vec<Vec<u8>> = got.iter().map(|p| std::fs::read(p).unwrap()).collect();
        assert_ne!(bytes[0], bytes[11]);
        let black = bytes.iter().take_while(|b| **b == bytes[0]).count();
        let white = bytes.iter().rev().take_while(|b| **b == bytes[11]).count();
        assert_eq!((black, white), (6, 6), "{name}: half dark, half light");
        let half_made = std::fs::read_dir(&paths.folder)
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().starts_with(".part"));
        assert!(!half_made, "{name}: the strip is renamed into place");
        let _ = std::fs::remove_dir_all(&paths.folder);
    }
}
