use super::*;

fn dot(out: &mut [u8], w: u32, x: u32, y: u32, px: [u8; 4]) {
    let i = ((y * w + x) * 4) as usize;
    out[i..i + 4].copy_from_slice(&px);
}

#[test]
fn a_layer_remembers_only_the_box_that_was_painted() {
    let mut l = Layer::new(10, 6);
    assert_eq!(l.rect(), None);
    l.paint(|out, w, h| {
        dot(out, w, 2, 1, [9; 4]);
        dot(out, w, 7, 4, [9; 4]);
        used(out, w, h)
    });
    assert_eq!(l.rect(), Some([2, 1, 8, 5]));
}

#[test]
fn painting_again_starts_from_nothing_and_counts_as_a_change() {
    let mut l = Layer::new(10, 6);
    l.paint(|out, w, h| {
        dot(out, w, 2, 1, [9; 4]);
        used(out, w, h)
    });
    let before = l.rev();
    l.paint(|out, w, h| {
        dot(out, w, 5, 5, [9; 4]);
        used(out, w, h)
    });
    assert_ne!(l.rev(), before);
    assert_eq!(l.rect(), Some([5, 5, 6, 6]), "the first dot is gone");
    l.clear();
    assert_eq!(l.rect(), None);
    assert!(l.px().iter().all(|&v| v == 0));
}

#[test]
fn it_is_laid_over_a_frame_by_its_own_coverage() {
    let mut l = Layer::new(2, 1);
    l.paint(|out, w, _| {
        dot(out, w, 0, 0, [100, 50, 0, 128]);
        Some([0, 0, 1, 1])
    });
    let mut frame = vec![200u8, 200, 200, 255, 200, 200, 200, 255];
    l.blend_onto(&mut frame);
    assert!((199..=201).contains(&frame[0]), "{frame:?}");
    assert!((149..=151).contains(&frame[1]), "{frame:?}");
    assert_eq!(frame[4..], [200, 200, 200, 255]);
}
