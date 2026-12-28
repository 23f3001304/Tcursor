use super::*;
use crate::shoot::hand::{letters, scroll};

const FROM: [f32; 2] = [200.0, 600.0];
const TO: [f32; 2] = [900.0, 150.0];

fn gaps(p: &[[f32; 2]]) -> Vec<f32> {
    let from = std::iter::once(&FROM).chain(p);
    from.zip(p)
        .map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1]))
        .collect()
}

#[test]
fn a_way_is_a_gentle_curve_and_ends_on_the_point() {
    let far = (TO[0] - FROM[0]).hypot(TO[1] - FROM[1]);
    for seed in ["a", "b", "Start a plan", "4 Create"] {
        let p = path(FROM, TO, 40.0, seed);
        let end = p.last().unwrap();
        assert!((end[0] - TO[0]).abs() < 0.01 && (end[1] - TO[1]).abs() < 0.01);
        let off = |q: &[f32; 2]| {
            ((q[0] - FROM[0]) * (TO[1] - FROM[1]) - (q[1] - FROM[1]) * (TO[0] - FROM[0])).abs()
                / far
        };
        let most = p.iter().map(off).fold(0.0, f32::max) / far;
        assert!((0.015..0.08).contains(&most), "{seed} bends by {most}");
    }
}

#[test]
fn it_starts_and_lands_softly_without_a_jump() {
    let g = gaps(&path(FROM, TO, 40.0, "x"));
    let fastest = g.iter().cloned().fold(0.0, f32::max);
    let at = g.iter().position(|v| *v == fastest).unwrap() as f32 / g.len() as f32;
    assert!((0.2..0.5).contains(&at), "the fast part is early: {at}");
    assert!(g[0] < fastest * 0.1 && g[g.len() - 1] < fastest * 0.02);
    for w in g.windows(2) {
        assert!((w[1] - w[0]).abs() < fastest * 0.2, "no jerk: {w:?}");
    }
}

#[test]
fn far_and_small_things_take_longer() {
    let long = |to, small| path(FROM, to, small, "x").len();
    assert!(long([240.0, 600.0], 60.0) < long(TO, 60.0));
    assert!(long(TO, 200.0) < long(TO, 14.0));
    assert!(long([5000.0, 600.0], 10.0) <= 72);
    assert!(path(FROM, FROM, 10.0, "x").is_empty());
}

#[test]
fn it_lands_inside_and_the_same_every_time() {
    for n in 0..200 {
        let seed = n.to_string();
        let [x, y] = land([100.0, 50.0, 60.0, 20.0], &seed);
        assert!((115.0..145.0).contains(&x) && (55.0..65.0).contains(&y));
        assert_eq!([x, y], land([100.0, 50.0, 60.0, 20.0], &seed));
    }
}

#[test]
fn typing_breathes_between_words() {
    let t = letters("Launch film", "x");
    assert_eq!(t.len(), 11);
    assert!(t.iter().all(|ms| (70.0..=250.0).contains(ms)));
    let word: f32 = t[1..6].iter().sum::<f32>() / 5.0;
    assert!(t[7] > word, "{t:?}");
}

#[test]
fn scrolling_gets_there_softly() {
    let s = scroll(-900.0);
    assert!((s.iter().sum::<f32>() + 900.0).abs() < 0.5);
    assert!(s[0].abs() < 1.0 && s[s.len() - 1].abs() < 1.0);
    assert!(scroll(20_000.0).len() <= 114);
}
