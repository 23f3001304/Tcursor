use super::*;
use crate::edit::clip::Clip;
use crate::edit::model::{Cut, Speed, Trim};

fn doc() -> EditDoc {
    EditDoc {
        clip_ms: 20_000,
        ..Default::default()
    }
}

#[test]
fn seconds_and_milliseconds_agree_both_ways() {
    assert_eq!(to_ms(12.345), Some(12_345));
    assert_eq!(to_ms(0.0), Some(0));
    for bad in [-0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(to_ms(bad), None);
    }
    assert_eq!(
        [say(12_000), say(12_500), say(12_340)],
        ["12", "12.5", "12.34"]
    );
    assert_eq!(say_span(0, 1_500), "0 to 1.5");
}

#[test]
fn a_cut_and_a_speed_change_move_the_finished_video_but_not_the_recordings_times() {
    let mut d = doc();
    d.cuts = vec![Cut {
        id: "c0".into(),
        start_ms: 4_000,
        end_ms: 6_000,
    }];
    d.speed = vec![Speed {
        id: "s0".into(),
        start_ms: 10_000,
        end_ms: 14_000,
        factor: 2.0,
    }];
    let c = Clock::of(&d, 20_000);
    assert_eq!(c.finished_ms(), 16_000);
    assert_eq!(c.finished_at(3_000), Some(3_000));
    assert_eq!(c.finished_at(5_000), None, "this moment was cut out");
    assert_eq!(c.finished_at(6_000), Some(4_000));
    assert_eq!(c.finished_at(12_000), Some(9_000));
    assert_eq!(c.recorded_at(9_000), 12_000);
    assert_eq!(c.shown_ms(3_000, 7_000), 2_000);
    assert_eq!(c.shown_ms(10_000, 14_000), 2_000);
    assert_eq!(c.shown_ms(4_200, 5_800), 0);
    assert_eq!(c.kept(), [(0, 4_000), (6_000, 20_000)]);
}

#[test]
fn a_trim_and_moved_clips_are_understood_too() {
    let mut d = doc();
    d.trim = Trim {
        in_ms: 2_000,
        out_ms: 18_000,
    };
    assert_eq!(Clock::of(&d, 20_000).finished_at(1_000), None);
    assert_eq!(Clock::of(&d, 20_000).nearest(18_000), Some(15_999));
    let part = |id: &str, a, b| Clip {
        id: id.into(),
        src_in_ms: a,
        src_out_ms: b,
        transition_in_ms: 0,
    };
    d.clips = vec![part("cl0", 10_000, 14_000), part("cl1", 2_000, 5_000)];
    let c = Clock::of(&d, 20_000);
    assert_eq!(c.finished_ms(), 7_000);
    assert_eq!(c.finished_at(2_000), Some(4_000));
    assert_eq!(c.kept(), [(10_000, 14_000), (2_000, 5_000)]);
}
