use super::*;
use crate::export::looks::ink::pen::Page;

const BOX: Frame = [0.0, 0.0, 4000.0, 1000.0];

fn pen() -> Pen {
    let still = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    Pen::new(Page::of([1920.0, 1080.0], still))
}

// The pixels of a wide box that lies so far to the left, and where its picture lies on the page.
fn at(pen: &mut Pen, x: f32) -> ([i32; 4], Frame) {
    let mut got = None;
    pen.apart(|p| {
        p.shift(x, 0.0);
        got = pixels(p, BOX, End::Soft);
    });
    let (w, [wide, high], on) = got.unwrap();
    ([w.from[0], w.from[1], wide as i32, high as i32], on)
}

#[test]
fn a_page_that_is_drawn_twice_gets_one_picture_that_covers_both_times() {
    let places = [-300.0, -700.0];
    let alone = places.map(|x| at(&mut pen(), x));
    assert_ne!(alone[0].0, alone[1].0);

    let mut pen = pen();
    let mut scout = pen.scout();
    for x in places {
        scout.apart(|p| {
            p.shift(x, 0.0);
            note(p, BOX, End::Soft);
        });
    }
    pen.seen = scout.seen;
    let both = places.map(|x| at(&mut pen, x));
    assert_eq!(both[0], both[1]);
    for (_, on) in alone {
        let all = both[0].1;
        assert!(all[0] <= on[0] + 1.0 && all[0] + all[2] >= on[0] + on[2] - 1.0);
    }
}

#[test]
fn what_is_never_on_the_page_is_not_drawn() {
    let mut pen = pen();
    pen.shift(-9000.0, 0.0);
    note(&mut pen, BOX, End::Soft);
    assert!(pen.seen.is_empty() && pixels(&mut pen, BOX, End::Soft).is_none());
}
