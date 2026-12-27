use super::*;

#[test]
fn a_hex_number_is_a_colour() {
    assert_eq!(hex(0xff0000), [1.0, 0.0, 0.0]);
    assert_eq!(hex(0x000080)[2], 128.0 / 255.0);
}

#[test]
fn words_on_a_colour_can_be_read() {
    assert_eq!(on(hex(0xffffff)), INK);
    assert_eq!(on(hex(0xffb340)), INK);
    assert_eq!(on(hex(0x1f6f9f)), PAPER);
    assert_eq!(on(hex(0x000000)), PAPER);
}

#[test]
fn three_bytes_and_two_opacities_survive_in_one_number() {
    let n = colour_in_one(hex(0xfedcba));
    assert_eq!(n as u32, 0xfedcba);
    let n = two_in_one(1.0, 0.5) as u32;
    assert_eq!((n >> 12, n & 4095), (4095, 2048));
    assert_eq!(two_in_one(-3.0, 7.0) as u32, 4095);
}

#[test]
fn a_gradient_knows_how_far_along_a_point_lies() {
    let p = Paint::two((INK, 1.0), (PAPER, 1.0), [10.0, 0.0], [10.0, 200.0]);
    let [a, b, c] = p.along();
    let at = |x: f32, y: f32| x * a + y * b + c;
    assert!(at(99.0, 0.0).abs() < 1e-6 && (at(0.0, 100.0) - 0.5).abs() < 1e-6);
    assert_eq!(Paint::from(INK).along(), [0.0; 3]);
}

#[test]
fn a_thin_paint_is_not_seen() {
    assert!(Paint::from(INK).seen());
    assert!(!Paint::from(INK).thin(0.0).seen());
}
