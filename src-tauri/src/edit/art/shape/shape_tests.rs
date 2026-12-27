use super::read::{oval, read, wedge};
use super::*;

fn near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.6)
}

#[test]
fn all_letters_of_a_path_are_understood() {
    let d = "M10,10h80v40H10z m0 60 l20-20.5.5 20 c0 5 10 5 10 0 s10-5 10 0 q5 10 10 0 t10 0 a5 5 0 1110 0";
    let o = read(d).unwrap();
    assert_eq!(o.0.len(), 2);
    assert!(o.0[0].closed && !o.0[1].closed);
    let b = o.bounds().unwrap();
    assert!(b[0] >= 9.9 && b[1] >= 9.9, "{b:?}");
}

#[test]
fn a_circle_of_two_arcs_is_round() {
    let o = read("M14 9a1 1 0 1 0 2 0a1 1 0 1 0 -2 0").unwrap();
    for [x, y] in o.flat(0.001).concat() {
        assert!(((x - 15.0).hypot(y - 9.0) - 1.0).abs() < 0.01, "{x} {y}");
    }
}

#[test]
fn what_is_written_reads_as_the_same_outline() {
    let o = read("M0 0C10 0 20 10 20 20L0 20Z").unwrap();
    assert_eq!(read(&o.write()).unwrap(), o);
}

#[test]
fn moving_it_moves_its_bounds() {
    let o = oval([50.0, 50.0], [20.0, 10.0]);
    assert!(near(o.bounds().unwrap(), [30.0, 40.0, 70.0, 60.0]));
    let m = after(&[2.0, 0.0, 0.0, 2.0, 5.0, 0.0], &SAME);
    assert!(near(
        o.moved(&m).bounds().unwrap(),
        [65.0, 80.0, 145.0, 120.0]
    ));
}

#[test]
fn a_wedge_of_a_quarter_lies_at_the_top_right() {
    let b = wedge([0.0, 0.0], [100.0, 60.0], 0.0, std::f32::consts::FRAC_PI_2).bounds();
    assert!(near(b.unwrap(), [0.0, -100.0, 100.0, 0.0]));
}

#[test]
fn a_faulty_path_is_told_and_never_breaks_anything() {
    for d in [
        "",
        "L1 2",
        "M1",
        "M0 0 X4",
        "M0 0 L",
        "M0 0 A1 1 0 5 0 3 3",
        "M1e99 0L1 1",
        "é",
        "M0 0Z4",
    ] {
        assert!(read(d).is_err(), "{d}");
    }
    let all: Vec<char> = "MmLlhVcSqTaAzZ0159.-+e, é".chars().collect();
    let mut seed = 7u32;
    for _ in 0..4000 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as usize
        };
        let long = next() % 40;
        let d: String = (0..long).map(|_| all[next() % all.len()]).collect();
        if let Ok(o) = read(&format!("M0 0{d}")) {
            o.flat(0.5);
            o.bounds();
        }
    }
}
