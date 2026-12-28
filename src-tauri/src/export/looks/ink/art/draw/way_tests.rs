use super::*;
use crate::edit::art::Art;
use crate::export::looks::ink::art::places::frame;
use serde_json::{json, Value};

fn part(v: Value) -> Part {
    serde_json::from_value(v).unwrap()
}

fn at(p: &Part, t: f32) -> Vec<P2> {
    way(p, &Live::of(&Art::default(), t, 4.0))
}

#[test]
fn a_line_follows_two_formulas() {
    let p = part(json!({"kind": "line", "curve": ["u * 1000", "100 * sin(u * tau + t)"]}));
    let line = at(&p, 0.0);
    assert_eq!(line.first(), Some(&[0.0, 0.0]));
    assert!((line.last().unwrap()[0] - 1000.0).abs() < 1e-3);
    let high = line.iter().fold(0.0f32, |m, q| m.max(q[1]));
    assert!((high - 100.0).abs() < 0.2, "{high}");
    assert!(line.len() < 200, "{}", line.len());
    let art = Art::default();
    let [x, y, w, h] = frame(&p, &Live::of(&art, 0.0, 4.0));
    assert!(x.abs() < 0.1 && (w - 1000.0).abs() < 0.1, "{x} {w}");
    assert!(
        (y + 100.0).abs() < 0.2 && (h - 200.0).abs() < 0.4,
        "{y} {h}"
    );
}

#[test]
fn a_straight_way_needs_few_points_and_a_corner_stays() {
    let p = part(json!({"kind": "line", "curve": ["u * 480", "if(u < 0.5, 0, 90)"]}));
    let line = at(&p, 0.0);
    assert!(line.len() < 60, "{}", line.len());
    let step = |w: &&[P2]| (w[1][1] - w[0][1]).abs() > 80.0 && w[1][0] - w[0][0] <= 1.01;
    assert_eq!(line.windows(2).filter(step).count(), 1);
}

#[test]
fn every_point_of_a_line_can_move() {
    let p = part(
        json!({"kind": "line", "points": [[0, 0], [100, [[0, 10], [1, 50, "linear"]]], ["200 + t", 0]]}),
    );
    assert_eq!(at(&p, 0.0), [[0.0, 0.0], [100.0, 10.0], [200.0, 0.0]]);
    assert_eq!(at(&p, 0.5)[1], [100.0, 30.0]);
    assert_eq!(at(&p, 2.0)[2], [202.0, 0.0]);
}

#[test]
fn both_pages_of_a_moving_frame_have_the_same_points() {
    let p =
        part(json!({"kind": "line", "curve": ["u * 1000", "300 * t * t * sin(u * tau * 3 + t)"]}));
    let art = Art::default();
    let page = |aside: f32| Live {
        aside,
        ..Live::of(&art, 1.0 + aside, 4.0)
    };
    let points = |aside: f32| {
        way(&p, &page(aside))
            .iter()
            .map(|q| q[0])
            .collect::<Vec<_>>()
    };
    assert_eq!(points(-0.02), points(0.02));
    assert_ne!(way(&p, &page(-0.02)), way(&p, &page(0.02)));
}
