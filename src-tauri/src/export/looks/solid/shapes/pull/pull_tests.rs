use super::super::super::place::{cross, dot};
use super::super::tests::letters;
use super::ears::filled;
use super::inset::inset;
use super::line::{area, bodies, untangled, P2};
use super::pull;

type Edges = Vec<[P2; 2]>;

fn circle(at: P2, r: f32, n: usize, back: bool) -> Edges {
    let p = |i: usize| {
        let a = (i % n) as f32 / n as f32 * std::f32::consts::TAU * if back { -1.0 } else { 1.0 };
        [at[0] + r * a.cos(), at[1] + r * a.sin()]
    };
    (0..n).map(|i| [p(i), p(i + 1)]).collect()
}

fn square(at: P2, half: f32) -> Edges {
    let p = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let p = p.map(|q| [at[0] + q[0] * half, at[1] + q[1] * half]);
    (0..4).map(|i| [p[i], p[(i + 1) % 4]]).collect()
}

// How much the faces of a front cover, and how much its outlines hold.
fn covered(edges: &Edges, round: f32) -> (f32, f32) {
    let (mut got, mut asked) = (0.0, 0.0);
    for b in bodies(edges, round) {
        let inner: Vec<Vec<P2>> = inset(&b, round).into_iter().map(|r| r.inner).collect();
        for b in untangled(inner) {
            let (points, faces) = filled(&b.loops);
            let one = |f: &[u32; 3]| area(&f.map(|i| points[i as usize])).abs();
            got += faces.iter().map(one).sum::<f32>();
            asked += b.loops.iter().map(|l| area(l)).sum::<f32>();
        }
    }
    (got, asked)
}

// The room that a body takes.
fn volume(edges: &Edges, deep: f32, round: f32) -> f32 {
    let m = pull(edges, deep, round);
    let one = |f: &[u32; 3]| {
        let [a, b, c] = f.map(|i| m.points[i as usize]);
        dot(a, cross(b, c)) / 6.0
    };
    m.faces.iter().map(one).sum()
}

#[test]
fn a_front_with_holes_is_filled_exactly_once() {
    let mut e = circle([0.0, 0.0], 1.0, 40, false);
    e.extend(circle([0.4, 0.1], 0.2, 24, true));
    e.extend(circle([-0.4, 0.1], 0.25, 24, true));
    for round in [0.0, 0.05, 0.11, 0.3] {
        assert_eq!(bodies(&e, round).len(), 1);
        let (got, asked) = covered(&e, round);
        assert!(
            (got - asked).abs() < 0.001 * asked,
            "{round}: {got} for {asked}"
        );
    }
}

#[test]
fn every_letter_has_a_clean_front_however_round_its_edges_are() {
    let all = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789&%$#@!?€§ßäöüéñ*+";
    for c in all.chars() {
        let e = letters(&c.to_string(), 1.0);
        let whole = volume(&e, 1.0, 0.0);
        for round in [0.0, 0.01, 0.03, 0.06] {
            let (got, asked) = covered(&e, round);
            assert!(
                (got - asked).abs() < 0.001 * whole,
                "{c} {round}: {got} for {asked}"
            );
            let part = volume(&e, 0.2, round) / 0.2 / whole;
            assert!(
                (0.6..1.001).contains(&part),
                "{c} {round}: {part} of the letter is left"
            );
        }
    }
}

#[test]
fn outlines_that_lie_on_each_other_become_one() {
    let mut e = square([0.0, 0.0], 0.5);
    e.extend(square([0.5, 0.0], 0.5));
    let all = bodies(&e, 0.0);
    assert_eq!((all.len(), all[0].loops.len()), (1, 1));
    assert!((area(&all[0].loops[0]) - 1.5).abs() < 1e-4);
}

#[test]
fn holes_stay_open_whichever_way_the_outlines_go() {
    let mut e = circle([0.0, 0.0], 1.0, 64, false);
    e.extend(circle([0.0, 0.0], 0.5, 64, true));
    let back: Edges = e.iter().rev().map(|[a, b]| [*b, *a]).collect();
    for e in [e, back] {
        let v = volume(&e, 1.0, 0.0);
        assert!((v - 0.75 * std::f32::consts::PI).abs() < 0.02, "{v}");
    }
}

#[test]
fn the_body_has_y_up() {
    let m = pull(&square([0.0, -2.0], 0.5), 0.2, 0.0);
    assert!(m.room()[0][1] > 1.4);
    // The picture on it is upright: its top edge lies at the highest corners.
    let top = m.points.iter().zip(&m.uv).filter(|(p, _)| p[1] > 2.49);
    assert!(top.clone().count() > 0 && top.into_iter().all(|(_, uv)| uv[1] < 0.01));
}

#[test]
fn outlines_without_any_sense_never_break_it() {
    let mut seed = 7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((seed >> 16) % 9) as f32 / 8.0
    };
    for n in 0..400 {
        let p: Vec<P2> = (0..3 + n % 14).map(|_| [next(), next()]).collect();
        let e: Edges = (0..p.len()).map(|i| [p[i], p[(i + 1) % p.len()]]).collect();
        let m = pull(&e, 0.2, next() * 0.1);
        assert!(
            m.sound()
                && m.points
                    .iter()
                    .flatten()
                    .all(|v| v.is_finite() && v.abs() < 2.0)
        );
    }
}
