use super::*;
use crate::edit::art::num::Num;
use crate::edit::art::Art;

const BOX: Frame = [100.0, 50.0, 400.0, 400.0];
const WIDE: [f32; 2] = [1600.0, 900.0];
const PICTURE: Own = Own {
    size: WIDE,
    whole: false,
    around: None,
};

fn of(p: Part) -> Laid {
    let art = Art::default();
    laid(&p, &Live::of(&art, 1.0, 4.0), &PICTURE, BOX)
}

fn see(x: f32, y: f32, w: f32, h: f32) -> Part {
    let mut p = Part::default();
    let n = |v: f32| Some(Num::Is(v));
    p.shown.see = Some(See {
        x: n(x),
        y: n(y),
        w: n(w),
        h: n(h),
        zoom: None,
    });
    p
}

#[test]
fn a_picture_keeps_its_proportions_and_is_only_cut_when_it_has_to_be() {
    let l = of(Part::default());
    assert_eq!(l.all, [100.0, 137.5, 400.0, 225.0]);
    assert!(!l.cut);
    let l = of(Part {
        clip: true,
        ..Part::default()
    });
    assert!(l.cut && l.all[3] == 400.0 && l.seen == BOX);
}

#[test]
fn the_part_that_is_wanted_fills_the_box_and_no_edge_of_the_picture_comes_in() {
    for (x, y, w, h) in [
        (0.0, 0.0, 0.2, 0.2),
        (0.4, 0.4, 0.2, 0.3),
        (0.9, 0.8, 0.1, 0.2),
        (0.0, 0.0, 1.0, 1.0),
    ] {
        let l = of(see(x, y, w, h));
        let [ax, ay, aw, ah] = l.all;
        let [x0, y0, x1, y1] = l.edges();
        let near = 1e-2;
        assert!(ax <= x0 + near && ay <= y0 + near, "{x} {y}: {:?}", l.all);
        assert!(
            ax + aw >= x1 - near && ay + ah >= y1 - near,
            "{x} {y}: {:?}",
            l.all
        );
        assert!((aw / ah - 16.0 / 9.0).abs() < 1e-3);
        if w < 1.0 {
            let whole = l.place([x, y, w, h]);
            assert!((whole[2] - whole[0] - w * aw).abs() < near, "it is cut");
        }
    }
}

#[test]
fn an_object_that_is_cut_out_fills_the_box_by_itself() {
    let art = Art::default();
    let own = Own {
        around: Some([0.25, 0.5, 0.5, 0.5]),
        ..PICTURE
    };
    let l = laid(&Part::default(), &Live::of(&art, 1.0, 4.0), &own, BOX);
    // 800 by 450 in a box of 400 by 400.
    assert_eq!(l.seen, [100.0, 137.5, 400.0, 225.0]);
    assert_eq!(l.all, [-100.0, -87.5, 800.0, 450.0]);
    assert!(!l.cut);
}
