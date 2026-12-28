use super::person::middle;
use super::planes;
use super::thing::{back, by_field};

#[test]
fn a_picture_fills_its_box_and_its_borders_go_on() {
    // Two points beside each other, red and blue.
    let rgb = [255, 0, 0, 0, 0, 255];
    let t = planes(&rgb, (2, 1), (8, 4), [2, 1, 4, 2], |_, v| v);
    assert_eq!((t.shape.clone(), t.data.len()), (vec![1, 3, 4, 8], 96));
    let at = |c: usize, x: usize, y: usize| t.data[c * 32 + y * 8 + x];
    assert_eq!((at(0, 0, 0), at(2, 0, 0)), (1.0, 0.0));
    assert_eq!((at(0, 7, 3), at(2, 7, 3)), (0.0, 1.0));
    assert!((at(0, 3, 1) - 0.75).abs() < 1e-6, "{}", at(0, 3, 1));
}

#[test]
fn a_webcam_of_any_shape_lies_in_the_middle() {
    assert_eq!(middle((1280, 720)), [0, 24, 1280, 720]);
    assert_eq!(middle((640, 480)), [128, 0, 1024, 768]);
    assert_eq!(middle((720, 1280)), [424, 0, 432, 768]);
}

#[test]
fn planes_become_fields() {
    // Three planes of two fields.
    assert_eq!(
        by_field(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2),
        [1.0, 3.0, 5.0, 2.0, 4.0, 6.0]
    );
}

#[test]
fn the_oldest_stands_in_while_there_are_too_few() {
    assert_eq!(back(2, 4).collect::<Vec<_>>(), [0, 1, 1, 1]);
    assert_eq!(back(9, 3).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(back(0, 2).collect::<Vec<_>>(), [0, 0]);
}
