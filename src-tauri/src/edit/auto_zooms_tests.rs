use super::click_zooms;
use crate::actions::model::{ActionEvent, ActionKind, ActionLog, LayoutId};
use crate::edit::model::{EditDoc, Zoom};
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::seed::build_default;
use crate::events::model::{Button, EventKind, EventLog, MouseEvent, ScreenInfo};
use crate::events::track::typing::TypingLog;
use crate::session::paths::ProjectPaths;
use crate::session::sync::SyncLog;
use crate::settings::model::Settings;

const VIDEO_START: u64 = 800;
const CLIP_MS: u32 = 60_000;

fn recording(name: &str, clicks: &[u32], typing: &[u32], auto_apply: bool) -> ProjectPaths {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_autozooms_{name}")),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let screen = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    let events = clicks
        .iter()
        .map(|&t| MouseEvent {
            t,
            kind: EventKind::Down,
            x: 900,
            y: 500,
            button: Some(Button::Left),
        })
        .collect();
    EventLog {
        started_unix_ms: 0,
        screen,
        events,
    }
    .save(&paths.events())
    .unwrap();
    TypingLog {
        ms: typing.to_vec(),
    }
    .save(&paths.typing())
    .unwrap();
    let act = |t, kind| ActionEvent { t, kind };
    ActionLog {
        actions: vec![
            act(20_800, ActionKind::ZoomHoldStart),
            act(22_800, ActionKind::ZoomHoldEnd),
            act(30_800, ActionKind::SetLayout(LayoutId::Camera)),
        ],
    }
    .save(&paths.actions())
    .unwrap();
    SyncLog {
        frames: (0..=1200).map(|k| VIDEO_START + k * 50).collect(),
        events_ms: 0,
        ..Default::default()
    }
    .save(&paths.sync())
    .unwrap();
    let mut settings = Settings::default();
    settings.zoom.auto_apply = auto_apply;
    std::fs::write(paths.settings(), serde_json::to_vec(&settings).unwrap()).unwrap();
    paths
}

fn spans(zooms: &[Zoom]) -> Vec<(u32, u32)> {
    zooms.iter().map(|z| (z.start_ms, z.end_ms)).collect()
}

fn never_overlap(zooms: &[Zoom]) {
    let mut s = spans(zooms);
    s.sort_unstable();
    assert!(s.windows(2).all(|w| w[0].1 <= w[1].0), "overlap in {s:?}");
}

#[test]
fn a_new_recording_opens_with_only_what_the_user_did_themselves() {
    let paths = recording("clean", &[2800, 40_800], &[], false);
    let doc = build_default(&paths);
    assert_eq!(doc.clip_ms, CLIP_MS);
    assert_eq!(
        spans(&doc.zooms),
        vec![(20_000, 22_450)],
        "the zoom held with the hotkey stays, the clicks add nothing"
    );
    let layouts: Vec<(u32, &str)> = doc
        .layout
        .iter()
        .map(|l| (l.start_ms, l.layout.as_str()))
        .collect();
    assert_eq!(layouts, vec![(0, "screen"), (30_000, "camera")]);
}

#[test]
fn auto_apply_seeds_exactly_what_click_zooms_would_add_to_the_clean_document() {
    let clicks = [2800, 21_000, 40_800, 50_000];
    let clean = recording("same_clean", &clicks, &[3500, 4200], false);
    let auto = recording("same_auto", &clicks, &[3500, 4200], true);
    let mut doc = build_default(&clean);
    let zooms = click_zooms(&clean, &doc);
    assert_eq!(zooms.len(), 3);
    apply(
        &mut doc,
        EditOp::AddZooms {
            zooms: zooms.clone(),
        },
    );
    assert_eq!(doc.zooms, build_default(&auto).zooms);
    assert_eq!(doc.zooms[1..], zooms, "the ids are the ones handed out");
}

#[test]
fn click_zooms_are_on_the_documents_clock_whatever_was_trimmed_or_cut() {
    let paths = recording("clock", &[10_800], &[11_800], false);
    let mut doc = build_default(&paths);
    let want = vec![(10_000, 11_000 + 2200 + 450)];
    assert_eq!(spans(&click_zooms(&paths, &doc)), want);
    doc.trim.in_ms = 5000;
    apply(
        &mut doc,
        EditOp::AddCut {
            start_ms: 6000,
            end_ms: 9000,
        },
    );
    assert_eq!(spans(&click_zooms(&paths, &doc)), want);
}

#[test]
fn click_zooms_step_aside_for_zooms_already_in_the_document() {
    let paths = recording("aside", &[2800, 21_000, 40_800], &[], false);
    let mut doc = build_default(&paths);
    let zooms = click_zooms(&paths, &doc);
    assert_eq!(spans(&zooms), vec![(2000, 4650), (40_000, 42_650)]);
    apply(&mut doc, EditOp::AddZooms { zooms });
    never_overlap(&doc.zooms);
    assert!(
        click_zooms(&paths, &doc).is_empty(),
        "asking twice adds nothing"
    );
}

#[test]
fn a_click_every_few_seconds_never_makes_overlapping_zooms() {
    for gap in (300..6000).step_by(130) {
        let clicks: Vec<u32> = (0..9).map(|i| 1000 + i * gap).collect();
        let paths = recording("dense", &clicks, &[], false);
        let doc = EditDoc {
            zooms: vec![],
            ..build_default(&paths)
        };
        let zooms = click_zooms(&paths, &doc);
        assert!(!zooms.is_empty());
        never_overlap(&zooms);
    }
}

#[test]
fn a_zoom_ends_with_the_clip_and_a_last_moment_click_makes_none() {
    let paths = recording("tail", &[59_000, 60_700], &[], false);
    let doc = build_default(&paths);
    assert_eq!(
        spans(&click_zooms(&paths, &doc)),
        vec![(58_200, CLIP_MS)],
        "the second click only extends the first zoom"
    );
    let paths = recording("tail_late", &[60_200], &[], false);
    let doc = build_default(&paths);
    assert!(click_zooms(&paths, &doc).is_empty());
}

#[test]
fn the_documents_own_zoom_settings_shape_the_click_zooms() {
    let paths = recording("settings", &[2800], &[], false);
    let mut doc = build_default(&paths);
    doc.settings.zoom.target_scale = 1.4;
    doc.settings.zoom.hold_ms = 1000;
    doc.settings.zoom.enabled = false;
    let zooms = click_zooms(&paths, &doc);
    assert_eq!(spans(&zooms), vec![(2000, 3450)]);
    assert_eq!(zooms[0].scale, 1.4);
}

#[test]
fn a_folder_without_a_recording_has_no_click_zooms() {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join("tcursor_autozooms_absent"),
    };
    assert!(click_zooms(&paths, &EditDoc::default()).is_empty());
}
