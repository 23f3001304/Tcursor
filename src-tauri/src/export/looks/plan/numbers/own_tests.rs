use super::*;
use bytemuck::Zeroable;

fn one(show: f32, box_: f32) -> U {
    let mut u = U::zeroed();
    u.0[row::RECT] = [box_, box_, box_ + 10.0, box_ + 10.0];
    u.0[row::HITS] = [box_, 5.0, 1.0, 40.0];
    u.0[row::KNOB] = [0.6, 0.5, 0.4, 0.3];
    u.0[row::RECT2] = [8.0, 0.7, 12.0, 0.0];
    u.0[row::OPT] = [0.1, 0.2, 0.3, 0.4];
    u.0[row::TINT] = [1.0, 0.5, 0.25, 1.0];
    u.0[row::TINT2] = [0.9, 0.8, 0.7, 1.0];
    u.0[row::FLIP][3] = show;
    u
}

#[test]
fn every_look_of_a_shared_pass_keeps_its_own_numbers() {
    let all = [one(0.4, 100.0), one(0.8, 200.0)];
    let mut u = all[0];
    members(&mut u, &all);
    assert_eq!((u.0[row::SIZE][3], u.0[row::FLIP][3]), (2.0, 0.8));
    let second = &u.0[row::PTS + MEMBER..row::PTS + 2 * MEMBER];
    assert_eq!(second[0], [200.0, 200.0, 210.0, 210.0]);
    assert_eq!(second[1], [200.0, 5.0, 1.0, 40.0]);
    assert_eq!(second[2], [8.0, 0.5, 0.7, 0.3]);
    assert_eq!(second[3], [0.1, 0.2, 0.3, 0.4]);
    assert_eq!(second[4], [1.0, 0.5, 0.25, 0.6]);
    assert_eq!(second[5], [0.9, 0.8, 0.7, 0.4]);
    assert_eq!(u.0[row::PTS + 1][2], 0.5);
}

#[test]
fn one_look_alone_shows_all_of_its_pass() {
    let u = one(0.3, 0.0);
    let mut shared = u;
    members(&mut shared, &[u]);
    assert_eq!(
        (shared.0[row::PTS + 1][2], shared.0[row::FLIP][3]),
        (1.0, 0.3)
    );
}

#[test]
fn no_more_looks_than_there_is_room_for() {
    let all = [one(1.0, 0.0); 9];
    let mut u = all[0];
    members(&mut u, &all);
    assert_eq!(u.0[row::SIZE][3], TOGETHER as f32);
    assert_eq!(u.0[row::POSE], [0.0; 4]);
}

#[test]
fn the_haze_is_as_strong_as_the_strongest() {
    assert_eq!(haze(&[one(0.5, 0.0), one(1.0, 0.0)]), [12.0, 0.3]);
    assert_eq!(haze(&[]), [0.0, 0.0]);
}
