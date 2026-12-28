use super::*;
use crate::export::looks::ink::pen::{Page, Pen, FILL};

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
            units: &a.units,
        },
        Side {
            quads: &qb,
            marks: &mb,
            units: &b.units,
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

// Something that is drawn around the middle of the page, small and then a little larger.
fn grown(sizes: [f32; 2], draw: impl Fn(&mut Pen, f32)) -> Vec<Quad> {
    let mut pen = Pen::new(page());
    for (nth, k) in sizes.into_iter().enumerate() {
        if nth == 1 {
            pen.again = Some(pen.many());
        }
        pen.apart(|pen| {
            pen.shift(PAGE[0] / 2.0, PAGE[1] / 2.0);
            pen.scale(k, k);
            draw(pen, k);
        });
    }
    pen.done().quads
}

#[test]
fn what_grows_stays_in_its_middle_while_it_is_blurred() {
    let round = |n: usize| -> Vec<[f32; 2]> {
        let turn = std::f32::consts::TAU / n as f32;
        let on = |i: usize| (turn * i as f32).sin_cos();
        (0..n).map(|i| [on(i).1 * 100.0, on(i).0 * 100.0]).collect()
    };
    type Draw = fn(&mut Pen, f32, Vec<[f32; 2]>);
    let shape: Draw = |pen, _, line| pen.shape(&[line], FILL, [1.0; 3]);
    // The same as a drawing whose own numbers grow.
    let own: Draw = |pen, k, line| {
        pen.scale(1.0 / k, 1.0 / k);
        let line = line.into_iter().map(|p| p.map(|v| v * k)).collect();
        pen.shape(&[line], FILL, [1.0; 3]);
    };
    for draw in [shape, own] {
        // Cut with more corners the larger it is, as outlines are.
        let quads = grown([4.0, 4.4], |pen, k| {
            draw(pen, k, round((k * 10.0) as usize * 4))
        });
        assert!(quads.len() > 10);
        let mut was = 0.0;
        for q in &quads {
            let (m, b) = (turn(q), q.0[2]);
            let ends = [put(&m, [b[0], b[1]]), put(&m, [b[2], b[3]])];
            let mid = [0, 1].map(|i| (ends[0][i] + ends[1][i]) / 2.0);
            // Without the room around it, which is wider for a small one.
            let wide = (ends[1][0] - ends[0][0]) * (1.0 - q.0[1][3] / (b[2] - b[0]));
            assert!(
                (mid[0] - 960.0).abs() < 0.1 && (mid[1] - 540.0).abs() < 0.1,
                "{mid:?}"
            );
            assert!(wide > was * 0.998, "{wide} after {was}");
            was = wide;
        }
        assert!((was - 880.0).abs() < 5.0, "{was}");
    }
}
