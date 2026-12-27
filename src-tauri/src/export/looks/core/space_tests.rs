use super::*;

const ONE: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn near(a: &Mat, b: &Mat) -> bool {
    let all = a.iter().flatten().zip(b.iter().flatten());
    all.into_iter().all(|(a, b)| (a - b).abs() < 1e-9)
}

fn flipped(m: &Mat) -> Mat {
    std::array::from_fn(|r| std::array::from_fn(|c| m[c][r]))
}

#[test]
fn turning_never_stretches_or_mirrors() {
    for (rx, ry, rz) in [
        (20.0, 0.0, 0.0),
        (0.0, -35.0, 0.0),
        (0.0, 0.0, 90.0),
        (12.0, 47.0, -130.0),
    ] {
        let m = turn(rx, ry, rz);
        assert!(near(&times(&m, &flipped(&m)), &ONE), "{rx} {ry} {rz}");
        assert!(
            near(&invert(&m), &flipped(&m)),
            "a mirror image: {rx} {ry} {rz}"
        );
    }
}

#[test]
fn undoing_a_view_brings_every_point_back() {
    let m = [[2.0, 0.3, 40.0], [-0.1, 1.5, 7.0], [0.0004, -0.0002, 1.1]];
    assert!(near(&times(&m, &invert(&m)), &ONE));
    let p = put(&invert(&m), put(&m, [310.0, 95.0]));
    assert!((p[0] - 310.0).abs() < 0.01 && (p[1] - 95.0).abs() < 0.01);
}

#[test]
fn a_view_from_the_side_has_no_way_back_and_says_zero() {
    let edge_on = [[1.0, 2.0, 0.0], [2.0, 4.0, 0.0], [0.0, 0.0, 1.0]];
    assert_eq!(invert(&edge_on), [[0.0; 3]; 3]);
}

#[test]
fn curves_start_and_end_where_they_say() {
    assert_eq!(
        [0.9, 1.0, 1.5, 2.0, 2.1].map(|t| smooth(t, 1.0, 2.0)),
        [0.0, 0.0, 0.5, 1.0, 1.0]
    );
    assert_eq!(hold(0.0, 1.0, 2.0, 3.0, 4.0), 0.0);
    assert_eq!(hold(2.5, 1.0, 2.0, 3.0, 4.0), 1.0);
    assert_eq!(hold(4.0, 1.0, 2.0, 3.0, 4.0), 0.0);
    assert!(over(0.0, 1.7).abs() < 1e-5 && (over(1.0, 1.7) - 1.0).abs() < 1e-5);
    assert!(over(0.7, 1.7) > 1.0);
}
