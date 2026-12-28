use super::*;
use crate::objects::fake::{thing, Place, BREAKS};
use std::cell::RefCell;

fn still(_: usize) -> Option<(f32, f32)> {
    Some((160.0, 90.0))
}

#[test]
fn a_film_gets_what_it_needs_and_hears_what_is_missing() {
    let Some(p) = Place::new("ahead").with(30, still) else {
        return;
    };
    let ball = thing((160.0, 90.0), 0, 1000);
    let broken = Object {
        id: "o2".into(),
        name: "Shoe".into(),
        points: vec![BREAKS],
        ..ball.clone()
    };
    let told = RefCell::new(Vec::new());
    let tell = |v: f32| told.borrow_mut().push(v);
    let all = [ball, broken];
    let missed = ahead(&p.0, &p.1, &all, &AtomicBool::new(false), &tell);
    assert_eq!(missed.len(), 1);
    assert!(missed[0].contains("\"Shoe\"") && missed[0].contains("It is broken."));
    assert_eq!(job::missing(&p.1, &all).len(), 1);
    let told = told.into_inner();
    assert!(told.windows(2).all(|w| w[0] <= w[1]), "{told:?}");
}

#[test]
fn an_export_that_is_stopped_does_not_look_for_the_rest() {
    let Some(p) = Place::new("ahead-stop").with(30, still) else {
        return;
    };
    let all = [thing((160.0, 90.0), 0, 1000)];
    ahead(&p.0, &p.1, &all, &AtomicBool::new(true), &|_| ());
    assert_eq!(job::missing(&p.1, &all).len(), 1);
}
