use super::*;
use crate::export::looks::ink::pen::{Page, Pen};

const PAGE: [f32; 2] = [1920.0, 1080.0];

fn page() -> Page {
    let still = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    Page::of(PAGE, still)
}

// Boxes that belong to somebody, as (whom, x).
fn seen(all: &[(u32, f32)]) -> Pen {
    let mut pen = Pen::new(page());
    for (mark, x) in all {
        pen.mark = *mark;
        pen.fill([*x, 100.0, x + 50.0, 150.0], 0.0, [1.0; 3]);
    }
    pen
}

fn taken(a: &[(u32, f32)], b: &[(u32, f32)]) -> (Vec<Quad>, Vec<usize>) {
    let (a, b) = (seen(a), seen(b));
    let side = |p: &Pen| (p.quads.clone(), p.marks.clone());
    let ((qa, ma), (qb, mb)) = (side(&a), side(&b));
    shots(
        Side {
            quads: &qa,
            marks: &ma,
        },
        Side {
            quads: &qb,
            marks: &mb,
        },
        PAGE,
        1.0,
    )
}

#[test]
fn what_stands_still_is_drawn_once() {
    let (quads, ends) = taken(&[(1, 0.0), (2, 90.0)], &[(1, 0.0), (2, 90.3)]);
    assert_eq!((quads.len(), ends), (2, vec![2]));
}

#[test]
fn what_moves_is_drawn_on_its_way_from_one_end_to_the_other() {
    let (quads, ends) = taken(&[(1, 0.0)], &[(1, 40.0)]);
    assert_eq!(ends.len(), 25);
    let x: Vec<f32> = quads.iter().map(|q| q.0[2][0]).collect();
    assert!(x.windows(2).all(|w| (w[1] - w[0] - 1.6).abs() < 1e-3));
    assert!(x[0] > 0.0 && x[24] < 40.0);
}

#[test]
fn something_new_does_not_make_the_others_fly_to_its_place() {
    let (quads, ends) = taken(&[(1, 0.0), (3, 900.0)], &[(1, 0.0), (2, 400.0), (3, 900.0)]);
    assert_eq!(ends.len(), 1);
    assert!(quads
        .iter()
        .all(|q| [0.0, 400.0, 900.0].contains(&q.0[2][0])));
}

#[test]
fn a_ground_that_goes_past_the_page_moves_too() {
    let wide = |x: f32| {
        let mut pen = Pen::new(page());
        pen.fill([x - 5000.0, -5000.0, x + 9000.0, 5000.0], 0.0, [1.0; 3]);
        pen.quads[0]
    };
    let far = moves(&wide(0.0), &wide(30.0), PAGE);
    assert!((far - 30.0).abs() < 0.5, "{far}");
    let beside = |x: f32| {
        let mut pen = Pen::new(page());
        pen.fill([x + 5000.0, 0.0, x + 5100.0, 100.0], 0.0, [1.0; 3]);
        pen.quads[0]
    };
    assert_eq!(moves(&beside(0.0), &beside(30.0), PAGE), 0.0);
}
