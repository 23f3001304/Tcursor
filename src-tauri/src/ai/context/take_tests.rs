use super::*;
use crate::events::model::{MouseEvent, ScreenInfo};

pub(crate) fn ev(t: u32, kind: EventKind, x: i32, y: i32) -> MouseEvent {
    MouseEvent {
        t,
        kind,
        x,
        y,
        button: None,
    }
}

pub(crate) fn take(dur_ms: u32, events: Vec<MouseEvent>) -> Take {
    Take {
        doc: EditDoc {
            clip_ms: dur_ms,
            ..Default::default()
        },
        log: EventLog {
            started_unix_ms: 0,
            screen: ScreenInfo {
                w: 1920,
                h: 1080,
                origin_x: 0,
                origin_y: 0,
            },
            events,
        },
        actions: vec![],
        cursor: CursorTrack::default(),
        typing: vec![],
        silence: None,
        dur_ms,
        shift: 0,
    }
}

#[test]
fn a_click_is_a_part_of_its_own_screen_on_the_documents_clock() {
    let mut t = take(9_000, vec![ev(3_100, EventKind::Down, 2880, 270)]);
    t.log.screen.origin_x = 1920;
    t.shift = -800;
    let c = t.clicks()[0];
    assert_eq!((c.t_ms, c.x, c.y), (2_300, 0.5, 0.25));
}

#[test]
fn only_layout_switches_count_as_layout_times() {
    let mut t = take(9_000, vec![]);
    t.actions = vec![ActionEvent {
        t: 2_000,
        kind: ActionKind::SetLayout(crate::actions::model::LayoutId::CameraOnly),
    }];
    t.shift = 500;
    assert_eq!(t.layout_times(), [2_500]);
}
