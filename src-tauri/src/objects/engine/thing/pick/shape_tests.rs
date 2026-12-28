use super::*;

fn drawn(on: impl Fn(usize, usize) -> f32) -> Vec<f32> {
    (0..ALL).map(|i| on(i % MASK, i / MASK)).collect()
}

fn mask(on: impl Fn(usize, usize) -> bool) -> Vec<f32> {
    drawn(|x, y| if on(x, y) { 8.0 } else { -8.0 })
}

fn at(x: usize, y: usize) -> [f32; 2] {
    [x, y].map(|v| (v as f32 + 0.5) / MASK as f32)
}

#[test]
fn specks_are_left_out_but_not_what_was_clicked() {
    let all = mask(|x, y| {
        let thing = (20..60).contains(&x) && (20..60).contains(&y);
        thing || (100..104).contains(&x) && (100..104).contains(&y) || (x, y) == (200, 9)
    });
    let s = Shape::of(&all, &[at(30, 30)]).unwrap();
    assert_eq!((s.area, s.sides), (1600, [20, 20, 60, 60]));
    let s = Shape::of(&all, &[at(30, 30), at(200, 9)]).unwrap();
    assert_eq!((s.area, s.sides), (1601, [20, 9, 201, 60]));
    assert!(s.has(at(200, 9)) && !s.has(at(101, 101)));
    assert_eq!(Shape::of(&mask(|_, _| false), &[at(1, 1)]), None);
}

#[test]
fn an_edge_is_firm_when_its_place_is_clear() {
    let soft = drawn(|x, _| 4.0 - x as f32 / 8.0);
    let s = Shape::of(&soft, &[]).unwrap();
    assert_eq!(s.area, 32 * MASK);
    assert!((s.firm - 24.0 / 40.0).abs() < 0.01, "{}", s.firm);
    assert_eq!(Shape::of(&mask(|x, _| x < 9), &[]).unwrap().firm, 1.0);
}

#[test]
fn two_shapes_are_compared() {
    let of = |to: usize| Shape::of(&mask(|x, y| x < to && y < 10), &[]).unwrap();
    let (a, b) = (of(30), of(40));
    assert_eq!((a.without(&b), b.without(&a), a.same(&b)), (0, 100, 0.75));
}

#[test]
fn a_card_is_a_box_and_a_ball_is_none() {
    // A card of 90 by 60 fields with corners that are 12 round, where a field is 1.5 times as wide as high.
    const WIDE: f32 = 1.5;
    let card = |x: usize, y: usize| {
        let far = [
            (x as f32 + 0.5 - 100.0).abs() * WIDE - 67.5 + 12.0,
            (y as f32 + 0.5 - 100.0).abs() - 30.0 + 12.0,
        ];
        far[0].max(0.0).hypot(far[1].max(0.0)) <= 12.0
    };
    let how = |m: Vec<f32>| Shape::of(&m, &[]).unwrap().boxed(WIDE);
    assert!(how(mask(card)) > 0.98, "{}", how(mask(card)));
    assert_eq!(how(mask(|x, y| x < 50 && y < 20)), 1.0);
    let star = mask(|x, y| x.abs_diff(100) * y.abs_diff(100) < 80 && x < 200 && y < 200);
    assert!(how(star.clone()) < 0.5, "{}", how(star));
}
