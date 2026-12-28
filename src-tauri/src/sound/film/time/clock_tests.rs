use super::*;
use crate::edit::clip::Clip;
use crate::edit::model::{Cut, Speed, Trim};

fn cut(start_ms: u32, end_ms: u32) -> Cut {
    Cut {
        id: "c0".into(),
        start_ms,
        end_ms,
    }
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 0.018, "{a} for {b}");
}

#[test]
fn a_moment_moves_with_cuts_and_speed() {
    let speed = [Speed {
        id: "s0".into(),
        start_ms: 4000,
        end_ms: 6000,
        factor: 2.0,
    }];
    let map = TimeMap::build(&Trim::default(), &[cut(1000, 2000)], &speed, &[], 10_000);
    let c = FilmClock::of(&map, 60);
    near(c.places(500)[0], 0.5);
    near(c.places(3000)[0], 2.0);
    near(c.places(5000)[0], 3.5);
    near(c.places(8000)[0], 6.0);
    near(c.secs(), 8.0);
}

#[test]
fn what_is_cut_out_is_nowhere_but_the_edge_belongs_to_the_cut() {
    let map = TimeMap::build(&Trim::default(), &[cut(1000, 2000)], &[], &[], 10_000);
    let c = FilmClock::of(&map, 60);
    assert!(c.places(1500).is_empty());
    near(c.places(1040)[0], 1.0);
    near(c.places(1980)[0], 1.0);
}

#[test]
fn a_clip_that_is_shown_twice_sounds_twice() {
    let clip = |id: &str| Clip {
        id: id.into(),
        src_in_ms: 1000,
        src_out_ms: 3000,
        transition_in_ms: 0,
    };
    let map = TimeMap::build(&Trim::default(), &[], &[], &[clip("a"), clip("b")], 10_000);
    let c = FilmClock::of(&map, 60);
    let at = c.places(1500);
    assert_eq!(at.len(), 2);
    near(at[1] - at[0], 2.0);
}

#[test]
fn a_stretch_over_a_cut_stays_one() {
    let map = TimeMap::build(&Trim::default(), &[cut(1000, 2000)], &[], &[], 10_000);
    let all = FilmClock::of(&map, 60).spans(500, 2500);
    assert_eq!(all.len(), 1);
    near(all[0].0, 0.5);
    near(all[0].1, 1.5);
}

// Thirty cuts at odd moments: the clock counts pictures like the export, so it does not run away.
#[test]
fn many_cuts_do_not_add_up_to_a_drift() {
    let cuts: Vec<Cut> = (0..30).map(|i| cut(i * 700 + 333, i * 700 + 451)).collect();
    let map = TimeMap::build(&Trim::default(), &cuts, &[], &[], 30_000);
    let c = FilmClock::of(&map, 60);
    let shown = map
        .frame_plan(60)
        .iter()
        .position(|k| *k == 25_000 * 60 / 1000)
        .unwrap();
    assert!((c.places(25_000)[0] - shown as f64 / 60.0).abs() < 1.0 / 60.0);
}
