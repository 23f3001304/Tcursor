use super::*;

fn one(from: f32, up: f32) -> Card {
    let mid = 667.0;
    Card {
        from,
        to: [from + (mid - from) * up, 400.0],
        half: [150.0, 80.0],
        up,
    }
}

#[test]
fn two_cards_in_one_place_end_up_next_to_each_other() {
    let (a, b) = (one(300.0, 1.0), one(900.0, 1.0));
    let (left, right) = (a.to[0] + way(a, b, true), b.to[0] + way(b, a, false));
    assert_eq!(right - left, 150.0 + 150.0 + GAP);
    let same = one(300.0, 1.0);
    assert!(way(a, same, true) < 0.0 && way(same, a, false) > 0.0);
}

#[test]
fn a_card_that_is_not_up_yet_pushes_nobody() {
    assert_eq!(way(one(300.0, 1.0), one(900.0, 0.0), true), 0.0);
    let mut last = 0.0;
    for i in 0..=50 {
        let now = way(one(300.0, 1.0), one(900.0, i as f32 / 50.0), true);
        assert!((now - last).abs() < 12.0, "{last} then {now}");
        last = now;
    }
}

#[test]
fn cards_on_different_heights_leave_each_other_alone() {
    let (a, mut b) = (one(300.0, 1.0), one(900.0, 1.0));
    b.to[1] = 700.0;
    assert_eq!(way(a, b, true), 0.0);
}
