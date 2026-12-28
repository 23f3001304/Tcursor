use super::clock::Clock;
use super::shape::shape;
use super::{Part, Way};

const PACE: (f32, f32, f32) = (100.0, 108.0, 116.0);

fn way(secs: f32, moments: &[f32], parts: &[(f32, Part)], energy: &[f32]) -> Way {
    shape(&Clock::fit(secs, moments, PACE), secs, parts, energy)
}

fn begins(w: &Way, at: f32) -> bool {
    w.bars.iter().any(|b| (b.at - at).abs() < 0.002)
}

#[test]
fn bars_follow_each_other_without_a_gap_to_the_last_chord() {
    for secs in [3.0, 8.0, 21.7, 64.0, 151.0] {
        let w = way(secs, &[], &[], &[]);
        assert_eq!(w.bars[0].at, 0.0);
        for b in w.bars.windows(2) {
            assert!((b[0].end() - b[1].at).abs() < 0.001, "{secs}");
        }
        assert!((w.bars.last().unwrap().end() - w.end).abs() < 0.002);
        assert!(w.end < secs && w.secs == secs);
    }
}

#[test]
fn a_bar_begins_at_every_moment_that_matters() {
    let at = [7.31, 16.84, 24.45];
    let w = way(32.0, &at, &[], &[]);
    assert!(at.iter().all(|m| begins(&w, *m)), "{:?}", w.bars);
}

// The pace may bend to meet a moment, but nobody may hear it.
#[test]
fn the_pace_hardly_changes_between_two_moments() {
    let w = way(40.0, &[6.1, 13.7, 22.9, 31.3], &[], &[]);
    let beats: Vec<f32> = w.bars.iter().map(|b| b.beat).collect();
    let (lo, hi) = beats
        .iter()
        .fold((9.0f32, 0.0f32), |a, b| (a.0.min(*b), a.1.max(*b)));
    assert!(hi / lo < 1.12, "{lo} to {hi}");
}

#[test]
fn moments_too_close_for_a_bar_are_struck_by_themselves() {
    let w = way(20.0, &[8.0, 8.4], &[], &[]);
    assert!(begins(&w, 8.0) && !begins(&w, 8.4));
    assert_eq!(w.loose, [8.4]);
}

#[test]
fn a_long_piece_has_a_beginning_a_middle_and_a_rest() {
    let w = way(90.0, &[], &[], &[]);
    let parts: Vec<Part> = w.bars.iter().filter(|b| b.first).map(|b| b.part).collect();
    assert_eq!(parts[0], Part::Intro);
    assert!(
        parts.contains(&Part::Main) && parts.contains(&Part::Break),
        "{parts:?}"
    );
    let loud = |p: Part| {
        let all: Vec<f32> = w
            .bars
            .iter()
            .filter(|b| b.part == p)
            .map(|b| b.energy)
            .collect();
        all.iter().sum::<f32>() / all.len() as f32
    };
    assert!(loud(Part::Intro) < loud(Part::Main) && loud(Part::Break) < loud(Part::Main));
}

#[test]
fn parts_that_were_asked_for_begin_where_they_should() {
    let told = [(0.0, Part::Intro), (6.0, Part::Main), (18.0, Part::End)];
    let w = way(26.0, &[0.0, 6.0, 18.0], &told, &[]);
    for (at, part) in told {
        let b = w.bars.iter().find(|b| (b.at - at).abs() < 0.002).unwrap();
        assert!(b.part == part && b.first, "{at}");
    }
}

#[test]
fn an_energy_curve_is_followed() {
    let w = way(40.0, &[], &[], &[0.1, 0.1, 0.9, 0.9]);
    let early = w
        .bars
        .iter()
        .filter(|b| b.at < 9.0)
        .map(|b| b.energy)
        .fold(0.0, f32::max);
    let late = w
        .bars
        .iter()
        .filter(|b| b.at > 24.0)
        .map(|b| b.energy)
        .fold(1.0, f32::min);
    assert!(early < 0.35 && late > 0.6, "{early} {late}");
}
