use super::*;
use crate::shoot::eyes::{Ask, Blind, Next};
use crate::shoot::run::fake::{thing, FakeStage};
use crate::shoot::run::stage::View;

struct Points(Vec<Option<[f32; 2]>>);

impl Eyes for Points {
    fn find(&mut self, _: &View, _: &str) -> Result<Option<[f32; 2]>, String> {
        Ok(self.0.remove(0))
    }

    fn next(&mut self, _: &View, _: &Ask) -> Result<Next, String> {
        unreachable!()
    }
}

fn stage() -> FakeStage {
    let things = vec![
        thing(1, "Start", Sort::Button, [0.0, 0.0, 200.0, 100.0]),
        thing(2, "Start", Sort::Button, [600.0, 300.0, 100.0, 50.0]),
        thing(3, "", Sort::Picture, [800.0, 400.0, 400.0, 300.0]),
    ];
    FakeStage::new(things, |_, _| {})
}

fn look(eyes: &mut dyn Eyes, what: &str) -> Result<Found, String> {
    locate(&mut stage(), eyes, what, Want::Press, false)
}

#[test]
fn the_picture_decides_between_two_of_the_same_name() {
    let mut second = Points(vec![Some([0.5, 0.45]), Some([0.5, 0.5])]);
    assert_eq!(look(&mut second, "Start").unwrap().thing.id, 2);
    assert_eq!(
        look(&mut Blind, "Start").unwrap().thing.id,
        1,
        "without eyes the larger one"
    );
}

#[test]
fn a_point_on_something_else_does_not_beat_the_names() {
    let mut off = Points(vec![Some([0.8, 0.8]), Some([0.5, 0.5])]);
    assert_eq!(look(&mut off, "Start").unwrap().thing.id, 1);
}

#[test]
fn a_closer_look_makes_the_point_exact_where_there_are_no_names() {
    // The cut-out begins at 0.6 and 0.6, since it has to lie in the picture.
    let mut eyes = Points(vec![Some([0.8, 0.8]), Some([0.25, 0.5])]);
    let f = look(&mut eyes, "the red block").unwrap();
    let at = f.at.unwrap();
    assert_eq!(f.thing.id, 3);
    assert!(
        (at[0] - 0.7 * 1280.0).abs() < 0.1 && (at[1] - 0.8 * 720.0).abs() < 0.1,
        "{at:?}"
    );
}

#[test]
fn what_nobody_sees_is_told() {
    let e = look(&mut Points(vec![None]), "the red block").unwrap_err();
    assert!(
        e.contains("\"the red block\"") && e.contains("\"Start\""),
        "{e}"
    );
}

#[test]
fn a_drawing_gives_no_way_around_what_is_never_done() {
    for what in ["the button Delete", "Send", "pay now"] {
        let mut eyes = Points(vec![Some([0.8, 0.8]), Some([0.25, 0.5])]);
        let e = look(&mut eyes, what).unwrap_err();
        assert!(e.contains("never does that"), "{what}: {e}");
    }
}
