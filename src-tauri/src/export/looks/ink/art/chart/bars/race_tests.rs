use super::above;

#[test]
fn a_bar_is_ahead_as_long_as_its_line_is_above_zero() {
    let line = [1.0, 1.0, -1.0, -1.0, 2.0];
    let at = |now: f32| above(&line, now, 0.2);
    assert_eq!([at(0.0), at(0.5), at(2.5), at(4.0)], [1.0, 1.0, 0.0, 1.0]);
    assert!((at(1.5) - 0.5).abs() < 1e-3, "half of them at the crossing");
}

#[test]
fn two_bars_that_are_nearly_alike_change_places_just_as_softly() {
    for d in [[5.0, -5.0], [0.001, -0.001]] {
        let mut was = 1.0;
        for i in 0..=100 {
            let now = above(&d, i as f32 / 100.0, 0.3);
            assert!(was - now < 0.03, "{was} then {now}");
            was = now;
        }
        assert_eq!(was, 0.0);
    }
}
