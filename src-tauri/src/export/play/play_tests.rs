use super::reel::{frame_of, Reel};
use super::*;
use crate::edit::clip::Clip;
use crate::edit::model::EditDoc;
use crate::export::preview::session::{with_warm, PreviewSession};
use crate::export::preview::take_tests::{edit, take, take_at};
use crate::export::preview::{jpeg_encode, PreviewAt};
use crate::platform::mock::MockSystem;
use crate::settings::cursor::CursorStyle;
use std::time::Instant;

const RAMP: &str = "16+T*200";

fn wait<T>(f: impl std::future::Future<Output = T>) -> T {
    tauri::async_runtime::block_on(f)
}

// Plays from `out_ms` and hands over each picture as it comes, until `take` has had enough.
fn play(
    session: &PlaySession,
    paths: &ProjectPaths,
    system: &dyn SystemPort,
    out_ms: u32,
    mut take: impl FnMut(u32, Vec<u8>) -> Option<u32>,
) {
    let (reel, folder) = (Reel::new(1, out_ms), paths.folder.to_str().unwrap());
    std::thread::scope(|s| {
        s.spawn(|| reel.end(session.roll(&reel, folder, system)));
        let mut at = out_ms;
        while let Some(px) = wait(reel.next(at)).expect("a picture") {
            let j = u32::from_le_bytes(px[..4].try_into().unwrap());
            match take(j, px[4..].to_vec()) {
                Some(next) => at = next,
                None => break,
            }
        }
        wait(reel.stop());
    });
}

fn still(session: &PreviewSession, paths: &ProjectPaths, sys: &dyn SystemPort, j: u32) -> Vec<u8> {
    let ms = PreviewAt::Out((j * 1000).div_ceil(FPS));
    with_warm(session, sys, paths.folder.to_str().unwrap(), |c, _| {
        let px = c.picture(ms).unwrap();
        Ok(jpeg_encode(&px, c.meta.out_w, c.meta.out_h).unwrap())
    })
    .unwrap()
}

// A pointer that crosses the picture and drags a streak behind it.
fn with_pointer(paths: &ProjectPaths) {
    let moves: Vec<_> = (0..=60)
        .map(|i| {
            serde_json::json!({
                "t": i * 16, "kind": "move", "x": 20 + i * 4, "y": 30 + i * 2, "button": null
            })
        })
        .collect();
    let screen = serde_json::json!({"w": 320, "h": 180, "origin_x": 0, "origin_y": 0});
    let all = serde_json::json!({"started_unix_ms": 0, "screen": screen, "events": moves});
    std::fs::write(paths.events(), all.to_string()).unwrap();
    edit(paths, |d| {
        d.settings.cursor.style = CursorStyle::Enhanced;
        d.settings.cursor.motion_blur = 1.0;
    });
}

// The recording has 30 pictures a second and the film 60, so it also matters which one is on.
fn plays_like_the_stills(name: &str, change: impl FnOnce(&mut EditDoc), from_ms: u32) {
    let Some(paths) = take_at(30, name, RAMP, 1000) else {
        return;
    };
    with_pointer(&paths);
    edit(&paths, change);
    let (session, stills) = (PlaySession::default(), PreviewSession::default());
    let mut seen = Vec::new();
    play(&session, &paths, &MockSystem, from_ms, |j, px| {
        seen.push((j, px));
        (seen.len() < 14).then_some(from_ms)
    });
    seen.sort_by_key(|(j, _)| *j);
    assert_eq!(
        seen[0].0,
        frame_of(from_ms),
        "the first picture is the asked one"
    );
    for (j, px) in &seen {
        let same = *px == still(&stills, &paths, &MockSystem, *j);
        assert!(same, "frame {j} differs from the paused one");
    }
    std::fs::remove_dir_all(&paths.folder).ok();
}

#[test]
fn playing_from_the_middle_shows_what_a_pause_there_shows() {
    plays_like_the_stills("play_middle", |_| {}, 500);
}

#[test]
fn playing_from_inside_a_dissolve_still_has_the_clip_that_is_leaving() {
    let clip = |id: &str, src_in_ms, src_out_ms, transition_in_ms| Clip {
        id: id.into(),
        src_in_ms,
        src_out_ms,
        transition_in_ms,
    };
    let cut = move |d: &mut EditDoc| {
        d.clips = vec![clip("c0", 500, 1000, 0), clip("c1", 0, 450, 200)];
    };
    plays_like_the_stills("play_dissolve", cut, 540);
}

#[test]
fn playing_from_inside_a_change_over_still_has_the_picture_it_leaves() {
    let cut = |d: &mut EditDoc| {
        let look = serde_json::json!({
            "id": "look0", "look": "circle", "start_ms": 300, "end_ms": 900
        });
        d.looks = vec![serde_json::from_value(look).unwrap()];
    };
    plays_like_the_stills("play_cut", cut, 500);
}

// What an effect looks back at was never played when somebody begins in the middle.
#[test]
fn playing_with_an_effect_that_looks_back_shows_what_a_pause_there_shows() {
    let trail = |d: &mut EditDoc| {
        let look = serde_json::json!({
            "id": "look0", "look": "made-picture", "start_ms": 100, "end_ms": 950,
            "made": {
                "on": "picture", "past": 0.5, "come": 0, "go": 0,
                "parts": [{"pixels": {"red": "max(red, past_red(x, y, 0.37))", "show": "1"}}]
            }
        });
        d.looks = vec![serde_json::from_value(look).unwrap()];
    };
    plays_like_the_stills("play_trail", trail, 600);
}

#[test]
fn a_run_that_was_overtaken_by_a_newer_one_is_turned_down() {
    let session = PlaySession::default();
    let [first, second] = [1, 2].map(|id| Arc::new(Reel::new(id, 0)));
    assert!(session.begin(&second).unwrap().is_none());
    assert!(session.begin(&first).is_err());
    assert!(
        session.end(1).is_none(),
        "a late stop leaves the newer one alone"
    );
    assert!(session.reel(2).is_some());
    assert_eq!(session.end(2).map(|r| r.id), Some(2));
}

#[test]
fn a_viewer_who_is_far_ahead_gets_pictures_from_there_on() {
    let Some(paths) = take("play_late", RAMP, 1000) else {
        return;
    };
    let mut seen = Vec::new();
    play(&PlaySession::default(), &paths, &MockSystem, 0, |j, _| {
        seen.push(j);
        Some(600)
    });
    let late = seen.iter().filter(|j| **j < 36).count();
    assert!(late <= 12, "{late} pictures nobody could see any more");
    assert!(seen.contains(&59), "and it still reaches the end");
    std::fs::remove_dir_all(&paths.folder).ok();
}

#[test]
fn a_reel_can_be_stopped_at_any_picture_and_the_next_one_draws() {
    let Some(paths) = take("play_twice", RAMP, 1000) else {
        return;
    };
    let session = PlaySession::default();
    for round in 0..16u32 {
        let (from, mut seen) = ((round % 2) * 500, Vec::new());
        play(&session, &paths, &MockSystem, from, |j, _| {
            seen.push(j);
            (seen.len() < 1 + round as usize).then_some(from)
        });
        let near = frame_of(from)..frame_of(from) + 6;
        assert!(near.contains(&seen[0]));
    }
    std::fs::remove_dir_all(&paths.folder).ok();
}

// Draws two seconds from each moment in TCURSOR_AT (ms, comma separated) of the project in TCURSOR_REC.
#[test]
#[ignore]
fn play_the_given_project() {
    let folder = std::env::var("TCURSOR_REC").expect("set TCURSOR_REC to a project folder");
    let at = std::env::var("TCURSOR_AT").unwrap_or("0".into());
    let paths = ProjectPaths {
        folder: PathBuf::from(&folder),
    };
    let platform = crate::platform::current();
    let (session, stills) = (PlaySession::default(), PreviewSession::default());
    for ms in at.split(',').map(|t| t.parse::<u32>().unwrap()) {
        let (t0, mut first, mut seen) = (Instant::now(), 0, Vec::new());
        play(&session, &paths, platform.system.as_ref(), ms, |j, px| {
            if seen.is_empty() {
                first = t0.elapsed().as_millis();
            }
            seen.push((j, px));
            (seen.len() < 120).then_some(ms)
        });
        let all = t0.elapsed().as_millis();
        let kb = seen.iter().map(|(_, px)| px.len()).sum::<usize>() / seen.len() / 1024;
        let fps = seen.len() as f64 * 1000.0 / (all - first).max(1) as f64;
        let same = |(j, px): &&(u32, Vec<u8>)| {
            let paused = still(&stills, &paths, platform.system.as_ref(), *j);
            if let Ok(to) = std::env::var("TCURSOR_OUT") {
                std::fs::write(format!("{to}/{j:05}-play.jpg"), px).unwrap();
                std::fs::write(format!("{to}/{j:05}-still.jpg"), &paused).unwrap();
            }
            *px == paused
        };
        let (of, same) = (
            seen.iter().step_by(17),
            seen.iter().step_by(17).filter(same),
        );
        let (same, of) = (same.count(), of.count());
        for name in ["new", "same"] {
            let t = Instant::now();
            still(&stills, &paths, platform.system.as_ref(), frame_of(ms) + 7);
            eprintln!(
                "a paused picture of a {name} moment: {} ms",
                t.elapsed().as_millis()
            );
        }
        eprintln!("from {ms} ms: first after {first} ms, then {fps:.0} a second, {kb} KB each, {same} of {of} are the paused frame");
    }
}
