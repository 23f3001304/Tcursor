use super::apply_saved;
use crate::edit::model::{Cut, EditDoc, Trim, Zoom};
use crate::edit::ops::api::EditOp;
use crate::events::model::{EventLog, ScreenInfo};
use crate::events::track::typing::TypingLog;
use crate::session::paths::ProjectPaths;
use crate::session::sync::SyncLog;

const VIDEO_START: u64 = 800;

fn smart(id: &str, start_ms: u32, end_ms: u32) -> Zoom {
    serde_json::from_str(&format!(
        r#"{{"id":"{id}","start_ms":{start_ms},"end_ms":{end_ms},"target":"cursor","scale":2.0,
            "easing":"smooth","smart_typing":true}}"#
    ))
    .unwrap()
}

fn project(name: &str, typing: &[u32], doc: EditDoc) -> ProjectPaths {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_refit_{name}")),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let screen = ScreenInfo {
        w: 1920,
        h: 1080,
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
    TypingLog {
        ms: typing.to_vec(),
    }
    .save(&paths.typing())
    .unwrap();
    SyncLog {
        frames: (0..=600).map(|k| VIDEO_START + k * 50).collect(),
        events_ms: 0,
        ..Default::default()
    }
    .save(&paths.sync())
    .unwrap();
    EditDoc {
        clip_ms: 30_000,
        ..doc
    }
    .save(&paths.edit())
    .unwrap();
    paths
}

fn run(paths: &ProjectPaths, op: &str) -> Vec<(u32, u32)> {
    let op: EditOp = serde_json::from_str(op).unwrap();
    let doc = apply_saved(&paths.folder.to_string_lossy(), op).unwrap();
    let _ = std::fs::remove_dir_all(&paths.folder);
    doc.zooms.iter().map(|z| (z.start_ms, z.end_ms)).collect()
}

fn two_smart_zooms() -> EditDoc {
    EditDoc {
        zooms: vec![smart("z0", 0, 500), smart("z1", 1000, 1500)],
        ..Default::default()
    }
}

#[test]
fn moving_smart_zooms_in_a_batch_refits_each_to_the_typing_like_moving_them_one_by_one() {
    let paths = project("batch", &[6300, 7000, 16_300], two_smart_zooms());
    let got = run(
        &paths,
        r#"{"op":"batch","ops":[
            {"op":"update_zoom","id":"z0","start_ms":5000},
            {"op":"batch","ops":[{"op":"update_zoom","id":"z1","start_ms":15000}]}]}"#,
    );
    assert_eq!(got, vec![(5000, 8400), (15_000, 17_700)]);
}

#[test]
fn an_update_that_moves_nothing_leaves_the_length_alone() {
    let paths = project("still", &[1300], two_smart_zooms());
    let got = run(
        &paths,
        r#"{"op":"batch","ops":[{"op":"update_zoom","id":"z0","scale":3.0}]}"#,
    );
    assert_eq!(got, vec![(0, 500), (1000, 1500)]);
}

#[test]
fn typing_is_read_on_the_clock_the_zooms_are_on_even_after_a_trim_and_a_cut() {
    let doc = EditDoc {
        trim: Trim {
            in_ms: 2000,
            out_ms: 0,
        },
        cuts: vec![Cut {
            id: "c0".into(),
            start_ms: 3000,
            end_ms: 4000,
        }],
        ..two_smart_zooms()
    };
    let paths = project("clock", &[6300, 7000], doc);
    let got = run(&paths, r#"{"op":"update_zoom","id":"z0","start_ms":5000}"#);
    assert_eq!(got[0], (5000, 8400));
}

#[test]
fn a_smart_zoom_keeps_an_end_or_a_start_dragged_by_hand() {
    let paths = project("end_drag", &[1300, 2000], two_smart_zooms());
    let got = run(
        &paths,
        r#"{"op":"update_zoom","id":"z0","start_ms":0,"end_ms":900}"#,
    );
    assert_eq!(
        got[0],
        (0, 900),
        "the timeline sends both edges on every drag"
    );
    let paths = project("start_drag", &[1300, 2000], two_smart_zooms());
    let got = run(
        &paths,
        r#"{"op":"update_zoom","id":"z1","start_ms":400,"end_ms":1500}"#,
    );
    assert_eq!(got[1], (400, 1500));
}

#[test]
fn a_smart_zoom_dragged_as_a_whole_still_refits_to_the_typing() {
    let paths = project("whole_drag", &[6300, 7000], two_smart_zooms());
    let got = run(
        &paths,
        r#"{"op":"update_zoom","id":"z0","start_ms":5000,"end_ms":5500}"#,
    );
    assert_eq!(got[0], (5000, 8400));
}
