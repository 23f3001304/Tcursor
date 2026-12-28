use super::*;
use crate::ai::frames::extract::jpeg_dims;
use crate::edit::object::Object;

fn glimpse(at: [usize; 4]) -> Glimpse {
    let (w, h) = (640, 360);
    let on = |i: usize| (at[0]..at[2]).contains(&(i % w)) && (at[1]..at[3]).contains(&(i / w));
    Glimpse {
        object: Object::default(),
        size: (w as u32, h as u32),
        rgb: vec![200; w * h * 3],
        shape: (0..w * h).map(|i| on(i) as u8 * 255).collect(),
    }
}

#[test]
fn a_small_object_is_shown_from_near_and_a_large_one_whole() {
    let (jpeg, part) = lit(&glimpse([300, 160, 364, 196])).unwrap();
    assert!(
        (part[2] - 0.1 / 0.45).abs() < 0.01 && part[2] == part[3],
        "{part:?}"
    );
    assert!(part[0] < 300.0 / 640.0 && part[0] + part[2] > 364.0 / 640.0);
    let (w, h) = jpeg_dims(&jpeg).unwrap();
    assert!(w == 960 && (530..=550).contains(&h), "{w} x {h}");
    let (_, part) = lit(&glimpse([20, 10, 600, 350])).unwrap();
    assert_eq!(part, [0.0, 0.0, 1.0, 1.0]);
}
