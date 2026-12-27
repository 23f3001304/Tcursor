use super::*;

fn at(run: f32, len: f32) -> f32 {
    Clock::new(run, len, 5.0, (1.0, 3.8)).t
}

#[test]
fn a_block_as_long_as_its_story_tells_it_at_natural_speed() {
    for i in 0..=50 {
        let run = i as f32 / 10.0;
        assert!((at(run, 5.0) - run).abs() < 1e-3, "{run}");
    }
}

#[test]
fn a_longer_block_only_stretches_the_rest_in_the_middle() {
    assert!((at(0.7, 20.0) - 0.7).abs() < 1e-3);
    assert!((at(19.3, 20.0) - 4.3).abs() < 1e-3);
    let mid = at(10.0, 20.0);
    assert!((1.0..3.8).contains(&mid), "{mid}");
}

#[test]
fn a_block_of_any_length_tells_the_whole_story_and_never_runs_backwards() {
    for len in [0.05, 0.4, 1.0, 2.2, 2.3, 5.0, 60.0] {
        let steps = (0..=200).map(|i| at(len * i as f32 / 200.0, len));
        let all: Vec<f32> = steps.collect();
        assert!(
            all[0].abs() < 1e-3 && (all[200] - 5.0).abs() < 1e-3,
            "{len}"
        );
        assert!(all.windows(2).all(|w| w[1] >= w[0] - 1e-4), "{len}");
    }
}

#[test]
fn a_change_over_has_arrived_on_its_last_frame() {
    for frames in [12, 60, 90] {
        let len = frames as f32 * FRAME;
        let through = |j: i32| Clock::new(j as f32 * FRAME, len, 1.0, (0.0, 1.0)).through();
        assert_eq!(through(0), 0.0);
        assert!(through(frames - 2) < 1.0);
        assert!((through(frames - 1) - 1.0).abs() < 1e-4);
    }
}

#[test]
fn screens_that_take_turns_end_on_the_one_they_began_with() {
    for len in [3.0, 5.0, 9.0, 31.0] {
        let end = Clock::new(len, len, 5.0, (1.0, 3.8)).moves(1.0, 4.0, 0.7, 0.5);
        assert!(
            (end % 5.0).min(5.0 - end % 5.0) < 1e-3,
            "{end} steps in {len} s"
        );
    }
}

#[test]
fn steady_travel_uses_the_whole_block() {
    for len in [2.0, 5.0, 40.0] {
        let go = |run: f32| Clock::new(run, len, 5.0, (1.0, 3.8)).steady(0.0, 5.0);
        assert!(
            go(0.0).abs() < 1e-3 && (go(len) - 1.0).abs() < 1e-3,
            "{len}"
        );
        let all: Vec<f32> = (0..=100).map(|i| go(len * i as f32 / 100.0)).collect();
        let leap = all.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
        assert!((all[50] - 0.5).abs() < 0.05 && leap < 0.02, "{len}: {leap}");
    }
}
