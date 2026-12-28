use super::*;
use crate::export::looks::ink::art::part::moved::leaned;

fn spot(on: Turn, frame: Frame) -> Spot {
    Spot {
        on,
        frame,
        round: 10.0,
        alpha: 1.0,
        tall: 0.0,
        shade: 0.0,
    }
}

fn corners(s: &Spot) -> [[f32; 2]; 4] {
    let [x, y, w, h] = s.frame;
    [[x, y], [x + w, y], [x + w, y + h], [x, y + h]].map(|at| put(&s.on, at))
}

fn near(a: &Spot, b: &Spot) {
    for (p, q) in corners(a).into_iter().zip(corners(b)) {
        assert!(
            (p[0] - q[0]).abs() < 0.05 && (p[1] - q[1]).abs() < 0.05,
            "{p:?} {q:?}"
        );
    }
}

fn some() -> [Spot; 3] {
    let turned = after(&stood([500.0, 300.0], 0.4), &sized([1.5, 1.5]));
    let leans = after(&moved([900.0, 200.0]), &leaned(30.0, -20.0, 900.0));
    [
        spot(moved([40.0, 80.0]), [0.0, 0.0, 100.0, 50.0]),
        spot(turned, [-20.0, 30.0, 300.0, 300.0]),
        spot(leans, [-100.0, -80.0, 200.0, 160.0]),
    ]
}

#[test]
fn it_sets_off_where_the_old_one_was_and_arrives_at_its_own_place() {
    for a in some() {
        for b in some() {
            near(&on_way(&b, (&a, &b), 0.0, true), &a);
            near(&on_way(&b, (&a, &b), 1.0, true), &b);
            near(&on_way(&a, (&a, &b), 0.0, false), &a);
            near(&on_way(&b, (&a, &b), 1.0, false), &b);
        }
    }
}

#[test]
fn what_keeps_its_proportions_is_never_stretched() {
    let [a, b, _] = some();
    for k in [0.0, 0.3, 0.7, 1.0] {
        let on = on_way(&b, (&a, &b), k, false).on;
        let (x, y) = (on[0].hypot(on[1]), on[2].hypot(on[3]));
        assert!((x - y).abs() < 1e-3 * x, "{x} {y} at {k}");
    }
}

#[test]
fn letters_go_on_as_large_as_the_old_ones_were() {
    let [a, b, _] = some();
    let (a, b) = (Spot { tall: 40.0, ..a }, Spot { tall: 20.0, ..b });
    let on = on_way(&b, (&a, &b), 0.0, false).on;
    let high = b.tall * on[2].hypot(on[3]);
    assert!((high - 40.0).abs() < 0.1, "{high}");
}

#[test]
fn it_turns_the_shorter_way_around() {
    let [a, b, _] = some();
    let a = Spot {
        on: stood([0.0; 2], 3.0),
        ..a
    };
    let b = Spot {
        on: stood([0.0; 2], -3.0),
        ..b
    };
    let turn = a.flat().between(&b.flat(), 0.5).turn;
    assert!((turn.abs() - PI).abs() < 0.01, "{turn}");
}
