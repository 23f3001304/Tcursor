use super::session::{with_warm, PreviewSession};
use super::*;
use crate::edit::model::{Cut, EditDoc, Trim};
use crate::edit::seed::load_or_seed;
use crate::platform::mock::MockSystem;
use crate::process::proc::ffcmd;
use crate::session::sync::SyncLog;
use crate::settings::background::BackgroundKind;
use crate::settings::cursor::CursorStyle;
use std::path::Path;

const BLACK_THEN_WHITE: &str = "if(lt(T,0.5),16,235)";

fn film(out: &Path, source: &str, luma: Option<&str>, codec: &[&str]) -> bool {
    let mut cmd = ffcmd("ffmpeg");
    cmd.args(["-v", "error", "-y", "-f", "lavfi", "-i", source]);
    if let Some(l) = luma {
        cmd.args(["-vf", &format!("geq=lum='{l}':cb=128:cr=128")]);
    }
    let made = cmd.args(codec).arg(out).status();
    made.map(|s| s.success()).unwrap_or(false)
}

pub(crate) fn take(name: &str, luma: &str, clip_ms: u64) -> Option<ProjectPaths> {
    take_at(60, name, luma, clip_ms)
}

pub(crate) fn take_at(fps: u32, name: &str, luma: &str, clip_ms: u64) -> Option<ProjectPaths> {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_take_{name}_{}", std::process::id())),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let x264 = ["-c:v", "libx264", "-qp", "0", "-pix_fmt", "yuv420p"];
    if !film(
        &paths.video(),
        &format!("color=c=black:s=320x180:r={fps}:d=1"),
        Some(luma),
        &x264,
    ) {
        eprintln!("SKIPPED: no ffmpeg on PATH");
        return None;
    }
    let events = r#"{"started_unix_ms":0,"screen":{"w":320,"h":180,"origin_x":0,"origin_y":0},
        "events":[{"t":0,"kind":"move","x":160,"y":90,"button":null}]}"#;
    std::fs::write(paths.events(), events).unwrap();
    SyncLog {
        frames: vec![0, clip_ms],
        ..Default::default()
    }
    .save(&paths.sync())
    .unwrap();
    edit(&paths, |d| {
        d.settings.cursor.style = CursorStyle::Hidden;
        d.settings.background.kind = BackgroundKind::Solid;
    });
    Some(paths)
}

pub(crate) fn edit(paths: &ProjectPaths, change: impl FnOnce(&mut EditDoc)) {
    let mut doc = load_or_seed(paths);
    change(&mut doc);
    doc.save(&paths.edit()).unwrap();
}

fn cold(paths: &ProjectPaths, out_ms: u32) -> Result<(Vec<u8>, usize)> {
    let (mut r, meta) = build_renderer(paths, &MockSystem)?;
    let px = composite_frame(&mut r, &meta, paths, PreviewAt::Out(out_ms))?;
    Ok((px, meta.out_w as usize))
}

fn warm(session: &PreviewSession, paths: &ProjectPaths, out_ms: u32) -> Vec<u8> {
    with_warm(
        session,
        &MockSystem,
        &paths.folder.to_string_lossy(),
        |c, p| {
            composite_frame(&mut c.renderer, &c.meta, p, PreviewAt::Out(out_ms))
                .map_err(|e| e.to_string())
        },
    )
    .unwrap()
}

fn centre((px, w): (Vec<u8>, usize)) -> u8 {
    let h = px.len() / 4 / w;
    px[(h / 2 * w + w / 2) * 4 + 1]
}

fn done(paths: ProjectPaths) {
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn a_pause_right_before_a_cut_never_shows_a_frame_from_inside_the_cut() {
    let Some(paths) = take("cut_edge", BLACK_THEN_WHITE, 1000) else {
        return;
    };
    edit(&paths, |d| {
        d.cuts = vec![Cut {
            id: "c0".into(),
            start_ms: 500,
            end_ms: 900,
        }]
    });
    assert!(centre(cold(&paths, 480).unwrap()) < 60);
    assert!(
        centre(cold(&paths, 495).unwrap()) < 60,
        "the export's frame here is the last one before the cut"
    );
    assert!(centre(cold(&paths, 505).unwrap()) > 180);
    done(paths);
}

#[test]
fn the_very_end_of_a_recording_shows_its_last_frame() {
    let Some(paths) = take("the_end", "if(lt(T,0.98),16,235)", 1040) else {
        return;
    };
    for out_ms in [1030, 1040] {
        let shown = cold(&paths, out_ms).map(centre);
        assert!(shown.is_ok(), "{out_ms}: {:?}", shown.err());
        assert!(shown.unwrap() > 180);
    }
    done(paths);
}

#[test]
fn a_camera_that_stopped_first_stays_on_its_last_picture() {
    let Some(paths) = take("camera_end", "16", 1000) else {
        return;
    };
    let vp8 = ["-c:v", "libvpx", "-b:v", "1M"];
    assert!(film(
        &paths.webcam(),
        "color=c=red:s=160x120:r=30:d=0.6",
        None,
        &vp8
    ));
    let red = |out_ms: u32| {
        let (px, _) = cold(&paths, out_ms).unwrap();
        px.chunks_exact(4)
            .filter(|p| p[2] > 180 && p[1] < 70 && p[0] < 70)
            .count()
    };
    let playing = red(300);
    assert!(playing > 400, "the camera is in the picture: {playing}");
    assert!(red(900) > playing / 2, "{} of {playing}", red(900));
    done(paths);
}

#[test]
fn a_new_cursor_style_shows_in_the_warm_preview_as_in_a_fresh_one() {
    let Some(paths) = take("cursor_style", "90", 1000) else {
        return;
    };
    let session = PreviewSession::default();
    let before = warm(&session, &paths, 500);
    edit(&paths, |d| d.settings.cursor.style = CursorStyle::Enhanced);
    let fresh = cold(&paths, 500).unwrap().0;
    assert_ne!(before, fresh, "the pointer is drawn now");
    assert!(warm(&session, &paths, 500) == fresh);
    done(paths);
}

#[test]
fn an_edit_saved_within_the_same_clock_tick_is_still_noticed() {
    let Some(paths) = take("same_tick", "90", 1000) else {
        return;
    };
    let session = PreviewSession::default();
    let _ = warm(&session, &paths, 500);
    let at = std::fs::metadata(paths.edit()).unwrap().modified().unwrap();
    edit(&paths, |d| d.settings.background.solid = [200, 30, 30]);
    std::fs::File::options()
        .write(true)
        .open(paths.edit())
        .unwrap()
        .set_modified(at)
        .unwrap();
    assert!(warm(&session, &paths, 500) == cold(&paths, 500).unwrap().0);
    done(paths);
}

#[test]
fn a_warm_session_knows_the_current_trim() {
    let Some(paths) = take("warm_trim", "90", 1000) else {
        return;
    };
    let session = PreviewSession::default();
    let trim = |_: ()| {
        with_warm(
            &session,
            &MockSystem,
            &paths.folder.to_string_lossy(),
            |c, _| Ok(c.meta.trim),
        )
        .unwrap()
    };
    trim(());
    let new = Trim {
        in_ms: 200,
        out_ms: 700,
    };
    edit(&paths, |d| d.trim = new);
    assert_eq!(trim(()), new);
    done(paths);
}
