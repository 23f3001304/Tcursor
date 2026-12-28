use super::talk;
use super::*;
use crate::objects::fake::{ball, thing, Place, BREAKS, ENDS, H, W};
use std::time::Instant;

fn ask() -> Ask {
    let o = thing((100.0, 90.0), 0, 1000);
    Ask::of(&o, (W as u32, H as u32))
}

#[test]
fn the_other_program_answers_picture_after_picture() {
    let p = Place::new("eyes");
    let mut eyes = (p.0.start)(&p.0.models, &ask()).unwrap();
    let mut middle = |at: f32, first: bool| {
        let Told::There(m) = eyes.look(&ball(Some((at, 90.0))), first).unwrap() else {
            panic!("it is there");
        };
        let sum: f32 = m.px.iter().map(|v| *v as f32).sum();
        let x = |i: usize| (i % m.w) as f32 + 0.5;
        let all = m.px.iter().enumerate().map(|(i, v)| x(i) * *v as f32);
        all.sum::<f32>() / sum / m.w as f32 * W as f32
    };
    for (at, first) in [(100.0, true), (140.0, false), (200.0, false)] {
        assert!((middle(at, first) - at).abs() < 2.0);
    }
    assert_eq!(eyes.look(&ball(None), false), Ok(Told::Nothing));
}

#[test]
fn a_model_that_breaks_says_why_and_a_program_that_ends_is_noticed() {
    let p = Place::new("eyes-broken");
    let one = |at: [f32; 3]| {
        let points = vec![at];
        let mut eyes = (p.0.start)(&p.0.models, &Ask { points, ..ask() }).unwrap();
        eyes.look(&ball(None), true).unwrap_err()
    };
    assert_eq!(one(BREAKS), "It is broken.");
    assert_eq!(one(ENDS), ENDED);
}

#[test]
fn a_program_that_is_something_else_is_turned_down() {
    let mut other = Command::new("cmd");
    other.args(["/c", "echo hello"]);
    assert_eq!(Program::start(other, &ask()).err().unwrap(), ENDED);
    let none = Command::new("there-is-no-such-program");
    let why = Program::start(none, &ask()).err().unwrap();
    assert!(why.contains("does not start"), "{why}");
}

#[test]
fn it_ends_as_soon_as_nobody_needs_it() {
    let p = Place::new("eyes-end");
    let eyes = (p.0.start)(&p.0.models, &ask()).unwrap();
    let began = Instant::now();
    drop(eyes);
    assert!(began.elapsed().as_secs() < 3);
}

#[test]
fn an_answer_of_the_wrong_size_never_takes_all_the_memory() {
    let mut huge = vec![1];
    huge.extend(u32::MAX.to_le_bytes());
    huge.extend(u32::MAX.to_le_bytes());
    assert!(talk::told(&mut &huge[..]).is_err());
}
