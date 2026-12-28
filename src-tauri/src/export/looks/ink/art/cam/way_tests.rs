use super::*;
use crate::export::looks::ink::pen::turn::put;

fn shot(x: f32, y: f32, wide: f32) -> Shot {
    Shot {
        mid: [x, y],
        wide,
        turn: 0.0,
        tip: 0.0,
        flip: 0.0,
    }
}

#[test]
fn every_way_begins_at_one_shot_and_ends_at_the_other() {
    for way in [Way::Auto, Way::Straight, Way::Arc] {
        for b in [
            shot(300.0, 200.0, 400.0),
            shot(9000.0, -500.0, 900.0),
            shot(800.0, 450.0, 1600.0),
        ] {
            let a = shot(800.0, 450.0, 1600.0);
            for (p, want) in [(0.0, &a), (1.0, &b)] {
                let got = between(&a, &b, way, p);
                let near = |x: f32, y: f32| (x - y).abs() < 0.5;
                assert!(near(got.wide, want.wide), "{way:?} {p}: {got:?}");
                assert!(near(got.mid[0], want.mid[0]) && near(got.mid[1], want.mid[1]));
            }
        }
    }
}

#[test]
fn a_far_flight_rises_and_a_near_one_does_not() {
    let (a, near, far) = (
        shot(0.0, 0.0, 400.0),
        shot(300.0, 0.0, 400.0),
        shot(4000.0, 0.0, 400.0),
    );
    let top = |b: &Shot| {
        (0..=20)
            .map(|i| between(&a, b, Way::Auto, i as f32 / 20.0).wide)
            .fold(0.0, f32::max)
    };
    assert!((top(&near) - 400.0).abs() < 1.0);
    assert!(top(&far) > 1500.0);
}

#[test]
fn coming_closer_keeps_one_point_of_the_picture_still() {
    let (a, b) = (shot(800.0, 450.0, 1600.0), shot(300.0, 200.0, 400.0));
    // Where both shots show the same point of the sheet in the same place.
    let k = (1.0 / b.wide, 1.0 / a.wide);
    let still = [0, 1].map(|i| (b.mid[i] * k.0 - a.mid[i] * k.1) / (k.0 - k.1));
    let on = |s: &Shot| put(&s.on(1920.0, 0.0).unwrap().0, still);
    let first = on(&a);
    for i in 1..=10 {
        let now = on(&between(&a, &b, Way::Straight, i as f32 / 10.0));
        assert!((now[0] - first[0]).abs() < 0.5 && (now[1] - first[1]).abs() < 0.5);
    }
}

#[test]
fn what_lies_above_the_sheet_is_larger_and_moves_faster() {
    let of = |x: f32, z: f32| {
        let (m, _) = shot(x, 450.0, 1600.0).on(1920.0, z).unwrap();
        let [a, b] = [put(&m, [900.0, 450.0]), put(&m, [1000.0, 450.0])];
        (a[0], b[0] - a[0])
    };
    assert!(of(800.0, 200.0).1 > of(800.0, 0.0).1);
    let run = |z: f32| (of(700.0, z).0 - of(800.0, z).0).abs();
    assert!(run(200.0) > run(0.0) && run(-200.0) < run(0.0));
    assert!(
        shot(0.0, 0.0, 100.0).on(1920.0, 200.0).is_none(),
        "it is behind the camera"
    );
}
