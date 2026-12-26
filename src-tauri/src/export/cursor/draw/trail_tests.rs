use super::*;

fn line(step_ms: u32, px_a_ms: f32) -> Trail {
    let mut t = Trail::default();
    for ms in (0..=300).step_by(step_ms as usize) {
        t.reach(ms, (ms as f32 * px_a_ms, 0.0));
    }
    t
}

fn length(t: &Trail) -> f32 {
    let at = t.smear(40.0, 1.0);
    let head = t.head().unwrap().0;
    head - at.first().map_or(head, |s| s.0 .0)
}

#[test]
fn it_is_as_long_at_thirty_pictures_a_second_as_at_a_hundred_and_twenty() {
    let (slow, fast) = (length(&line(30, 2.0)), length(&line(10, 2.0)));
    assert!((slow - fast).abs() < 12.0, "{slow} {fast}");
    assert!((fast - 200.0).abs() < 12.0, "a tenth of a second: {fast}");
}

#[test]
fn it_is_one_stroke_and_not_a_row_of_copies() {
    let at = line(30, 3.0).smear(40.0, 1.0);
    let gaps = at.windows(2).map(|w| w[1].0 .0 - w[0].0 .0);
    let widest = gaps.fold(0.0, f32::max);
    assert!(widest < 12.0, "{widest}");
    assert!(at.len() <= MOST as usize);
}

#[test]
fn it_fades_towards_its_end_and_is_as_dark_at_any_speed() {
    let dark = |speed: f32| {
        let at = line(10, speed).smear(40.0, 0.8);
        let near = at.iter().rev().take_while(|s| {
            let head = 300.0 * speed;
            head - s.0 .0 < 24.0
        });
        1.0 - near.fold(1.0, |left, s| left * (1.0 - s.1))
    };
    assert!(
        (dark(1.0) - dark(4.0)).abs() < 0.12,
        "{} {}",
        dark(1.0),
        dark(4.0)
    );
    let at = line(10, 2.0).smear(40.0, 0.8);
    assert!(
        at.windows(2).all(|w| w[0].1 <= w[1].1),
        "oldest is faintest"
    );
}

#[test]
fn a_resting_pointer_and_a_blur_of_none_leave_nothing() {
    assert!(line(10, 0.0).smear(40.0, 1.0).is_empty());
    assert!(line(10, 2.0).smear(40.0, 0.0).is_empty());
    assert!(Trail::default().smear(40.0, 1.0).is_empty());
}

#[test]
fn it_is_gone_a_tenth_of_a_second_after_the_stop() {
    let mut t = line(10, 2.0);
    for ms in (310..=410).step_by(10) {
        t.reach(ms, (600.0, 0.0));
    }
    assert!(t.smear(40.0, 1.0).is_empty());
}

#[test]
fn going_back_in_time_forgets_what_comes_after() {
    let mut t = line(10, 2.0);
    t.reach(100, (0.0, 0.0));
    let furthest = t
        .smear(40.0, 1.0)
        .iter()
        .map(|s| s.0 .0)
        .fold(0.0, f32::max);
    assert!(furthest < 200.0, "{furthest}");
}
