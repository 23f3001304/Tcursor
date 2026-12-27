use super::*;
use crate::ai::frames::extract::jpeg_dims;

fn cells(n: usize, w: u32, h: u32) -> Vec<Cell> {
    (0..n)
        .map(|i| Cell {
            label: format!("{} at {i} s", i + 1),
            frame: Frame::flat(w, h, [200, 120, 40]),
        })
        .collect()
}

#[test]
fn every_sheet_stays_inside_the_largest_allowed_size() {
    for (w, h) in [(1920, 1080), (1080, 1920), (1000, 1000), (1920, 300)] {
        for n in 1..=9 {
            for strip in [false, true] {
                let jpg = sheet(cells(n, w, h), strip).unwrap();
                let (sw, sh) = jpeg_dims(&jpg).unwrap();
                assert!(
                    sw <= LONG_EDGE && sh <= LONG_EDGE,
                    "{n} of {w}x{h} (strip {strip}) gave {sw}x{sh}"
                );
            }
        }
    }
}

#[test]
fn one_wide_picture_uses_the_whole_width() {
    let jpg = sheet(cells(1, 1920, 1080), false).unwrap();
    assert_eq!(jpeg_dims(&jpg), Some((1920, 1080 + LABEL)));
}

#[test]
fn a_crop_takes_exactly_the_part_that_was_asked_for() {
    let mut f = Frame::flat(100, 50, [0, 0, 0]);
    let at = ((10 * 100 + 80) * 4) as usize;
    f.px[at] = 255;
    let c = crop(&f, [0.8, 0.2, 0.1, 0.4]);
    assert_eq!((c.w, c.h), (10, 20));
    assert_eq!(c.px[0], 255);
    let edge = crop(&f, [1.0, 1.0, 0.5, 0.5]);
    assert_eq!((edge.w, edge.h), (1, 1), "never empty, never outside");
}
