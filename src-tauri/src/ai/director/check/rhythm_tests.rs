use super::*;
use crate::ai::director::eyes::Frame;

const PAPER: [u8; 3] = [240, 245, 247];

// Boxes as [left, top, width, height] in parts of the picture.
fn picture(boxes: &[[f32; 4]]) -> Frame {
    let mut f = Frame::flat(480, 270, PAPER);
    for [x, y, w, h] in boxes {
        let span = |a: f32, b: f32, n: f32| (a * n) as usize..((a + b) * n) as usize;
        for row in span(*y, *h, 270.0) {
            for col in span(*x, *w, 480.0) {
                // Stripes, as letters are.
                if col % 6 < 3 {
                    f.px[(row * 480 + col) * 4..][..3].copy_from_slice(&[20, 18, 22]);
                }
            }
        }
    }
    f
}

fn film(secs: u32, at: impl Fn(f32) -> Vec<[f32; 4]>) -> Vec<String> {
    let all: Vec<Moment> = (0..secs * 4)
        .map(|i| Moment::of(i * STEP_MS, &picture(&at(i as f32 / 4.0))))
        .collect();
    told(&all, STEP_MS, say)
}

#[test]
fn a_film_in_which_something_always_happens_is_left_alone() {
    let said = film(8, |t| vec![[t * 0.1, t * 0.08, 0.2, 0.3]]);
    assert!(said.is_empty(), "{said:?}");
}

#[test]
fn empty_pictures_and_dead_stops_are_named_with_their_time() {
    let said = film(10, |t| match t {
        t if t < 3.0 => vec![[t * 0.1, 0.2, 0.2, 0.3]],
        t if t < 4.0 => vec![],
        t if t < 7.0 => vec![[0.6, 0.5, 0.3, 0.2]],
        t => vec![[0.1, 0.9 - t * 0.09, 0.5, 0.1]],
    });
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("empty 3 to 4 s"), "{said:?}");
    assert!(said[1].contains("moves at all 4 to 6.75 s"), "{said:?}");
}

#[test]
fn the_last_picture_may_stand_a_little() {
    let end = |rest: f32| {
        film(8, move |t| {
            let x = t.min(8.0 - rest) * 0.1;
            vec![[x, 0.3, 0.2, 0.2]]
        })
    };
    assert!(end(2.0).is_empty());
    assert!(end(4.0)[0].contains("Nothing moves"));
}

#[test]
fn one_layout_again_and_again_is_named() {
    let slides = film(16, |t| match (t / 2.0) as u32 % 2 {
        0 => vec![
            [0.1, 0.35 + t * 0.001, 0.4, 0.25],
            [0.0, 0.9, t / 32.0, 0.05],
        ],
        n => vec![[0.5, (t + n as f32) * 0.04, 0.4, 0.3]],
    });
    let line = slides.iter().find(|l| l.contains("like slides"));
    assert!(
        line.is_some_and(|l| l.contains("0, 4, 8, 12")),
        "{slides:?}"
    );
}
