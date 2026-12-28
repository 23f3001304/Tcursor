use super::{apart, from_zero};

#[test]
fn lines_leave_zero_when_their_numbers_are_far_from_it() {
    let both = |lo, hi| [from_zero(lo, hi, false), from_zero(lo, hi, true)];
    assert_eq!(both(3.0, 90.0), [true, true]);
    assert_eq!(both(34.0, 66.0), [true, false], "a scale says so");
    assert_eq!(both(950.0, 1000.0), [false, false]);
}

#[test]
fn names_that_would_meet_make_room_and_stay_in_their_order() {
    let mut at = [100.0, 104.0, 20.0];
    apart(&mut at, 30.0, 0.0, 110.0);
    assert!(at[1] - at[0] > 29.0 && at[1] <= 110.0, "{at:?}");
    assert_eq!(at[2], 20.0);
}
