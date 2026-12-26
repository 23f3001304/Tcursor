use super::*;
use crate::actions::model::{ActionEvent, ActionKind, LayoutId};
use crate::ai::context::take::tests::{ev, take};
use crate::edit::captions::Caption;
use crate::events::model::EventKind::{Down, Move};
use crate::events::track::cursortype::{CursorTrack, CursorType};

const ROOM: u32 = 100_000;

fn busy_take() -> Take {
    let mut t = take(
        9_000,
        vec![
            ev(500, Down, 192, 108),
            ev(500, Move, 192, 108),
            ev(3_500, Down, 960, 540),
        ],
    );
    t.actions = vec![ActionEvent {
        t: 2_000,
        kind: ActionKind::SetLayout(LayoutId::CameraOnly),
    }];
    t.typing = vec![4_000, 4_200, 4_400];
    t.cursor = CursorTrack {
        samples: vec![(1_000, CursorType::IBeam), (1_500, CursorType::Arrow)],
    };
    t.doc.captions = vec![Caption {
        id: "c0".into(),
        start_ms: 600,
        end_ms: 1_800,
        text: "Hi, this is me".into(),
        words: vec![],
    }];
    t
}

#[test]
fn region_corners_and_center() {
    assert_eq!(region(0, 0, 1920, 1080), "top-left");
    assert_eq!(region(1919, 0, 1920, 1080), "top-right");
    assert_eq!(region(0, 1079, 1920, 1080), "bottom-left");
    assert_eq!(region(1919, 1079, 1920, 1080), "bottom-right");
    assert_eq!(region(960, 540, 1920, 1080), "center");
    assert_eq!(region(0, 540, 1920, 1080), "left");
    assert_eq!(region(1919, 540, 1920, 1080), "right");
    assert_eq!(region(960, 0, 1920, 1080), "top");
    assert_eq!(region(960, 1079, 1920, 1080), "bottom");
}

#[test]
fn every_kind_of_moment_has_its_own_line_in_time_order() {
    assert_eq!(
        serialize(&busy_take(), ROOM).lines().collect::<Vec<_>>(),
        [
            "clip 9.0s, screen 1920x1080",
            "0.5s click (0.10,0.10) top-left",
            "0.6-1.8s says \"Hi, this is me\"",
            "1.0-1.5s text field",
            "1.8-3.5s quiet",
            "2.0s layout -> camera_only",
            "3.5s click (0.50,0.50) center",
            "4.0-4.4s typing",
            "4.4-9.0s quiet",
        ]
    );
}

#[test]
fn every_line_shifts_onto_the_documents_clock_and_captions_are_already_on_it() {
    let mut t = busy_take();
    t.shift = -500;
    let out = serialize(&t, ROOM);
    for line in [
        "0.0s click (0.10,0.10)",
        "0.6-1.8s says",
        "0.5-1.0s text field",
        "1.5s layout",
        "3.0s click",
        "3.5-3.9s typing",
        "3.9-9.0s quiet",
    ] {
        assert!(out.contains(line), "{line} is missing from\n{out}");
    }
}

#[test]
fn a_shift_past_the_start_stops_at_zero() {
    let mut t = busy_take();
    t.shift = -5_000;
    assert!(serialize(&t, ROOM).contains("0.0s click"));
}

#[test]
fn a_click_on_a_second_monitor_is_told_in_that_screens_own_terms() {
    let mut t = take(9_000, vec![ev(1_000, Down, 2880, 540)]);
    t.log.screen.origin_x = 1920;
    assert!(serialize(&t, ROOM).contains("click (0.50,0.50) center"));
    let mut t = take(9_000, vec![ev(1_000, Down, -960, 540)]);
    t.log.screen.origin_x = -1920;
    assert!(serialize(&t, ROOM).contains("click (0.50,0.50) center"));
}

#[test]
fn a_long_take_is_told_to_its_end_however_little_room_there_is() {
    let events = (0..3_600).map(|i| ev(i * 1_000, Down, 100, 100)).collect();
    let mut t = take(3_600_000, events);
    t.typing = (0..3_600)
        .flat_map(|i| [i * 1_000, i * 1_000 + 90])
        .collect();
    let full = serialize(&t, ROOM);
    assert!(full.contains("3599.0s click"));
    for room in [20_000, 4_000, 400] {
        let out = serialize(&t, room);
        assert!(tokens(&out) <= room, "{} over {room}", tokens(&out));
        let last = out.lines().rfind(|l| l.contains("click")).unwrap();
        assert!(last.contains("3599.0s"), "{last}");
    }
    assert!(serialize(&t, 400).contains("clicks, mostly top-left"));
}

#[test]
fn the_same_recording_always_reads_the_same() {
    assert_eq!(serialize(&busy_take(), ROOM), serialize(&busy_take(), ROOM));
}

#[test]
fn every_frame_sent_is_listed_with_its_time_in_the_order_it_is_sent() {
    assert_eq!(
        frame_lines(&[2300, 14_000]),
        "\nframe 1 at 2.3s\nframe 2 at 14.0s"
    );
    assert_eq!(frame_lines(&[]), "");
}
