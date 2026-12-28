use super::*;
use crate::shoot::desktop::fake::{desk, holds, Both, Desk, NAME, START};
use crate::shoot::eyes::{Ask, Blind, Eyes, Next};
use crate::shoot::run::stage::View;
use crate::shoot::run::{plan, Player, Stop, Watch};
use crate::shoot::steps::{Act, Step};

fn play(d: &Both, steps: &[Step]) -> Result<(), Stop> {
    let mut w = d.window()?;
    Player::new(&mut w, &mut Blind, &Watch::default(), 1.0, None).play(steps)
}

fn steps() -> [Step; 2] {
    [
        Step::new(Act::Click, "Start", ""),
        Step::new(Act::Type, "Name", "Spring plan"),
    ]
}

#[test]
fn it_works_in_the_window_at_its_real_place() {
    let d = desk();
    play(&d, &steps()).unwrap();
    let d = d.0.borrow();
    assert_eq!(
        (d.pressed.as_slice(), d.typed.as_str()),
        (&[START, NAME][..], "Spring plan")
    );
    assert!(!d.down);
    assert!(
        d.way.iter().all(|p| holds(d.place, *p)),
        "never outside of the window"
    );
}

#[test]
fn it_begins_where_the_pointer_is() {
    let d = desk();
    d.0.borrow_mut().pointer = [1000.0, 900.0];
    play(&d, &steps()[..1]).unwrap();
    assert_eq!(d.0.borrow().way[0], [1000.0, 900.0]);
}

#[test]
fn a_hand_on_the_mouse_or_esc_ends_it_at_once() {
    let took: [fn(&mut Desk); 2] = [|d| d.pointer[0] += 40.0, |d| d.esc = true];
    for f in took {
        let d = desk();
        d.0.borrow_mut().then = Some((50, f));
        let e = play(&d, &steps()).unwrap_err();
        assert_eq!(e.why, YOURS);
        let d = d.0.borrow();
        assert_eq!(d.waits, 50, "not one step more");
        assert!(d.pressed.is_empty() && d.typed.is_empty());
    }
}

#[test]
fn a_button_is_let_go_when_the_person_takes_over() {
    let d = desk();
    let mut w = d.window().unwrap();
    w.touch([110.0, 110.0], Touch::Move).unwrap();
    w.touch([110.0, 110.0], Touch::Down).unwrap();
    assert!(d.0.borrow().down);
    d.0.borrow_mut().pointer = [0.0, 0.0];
    assert_eq!(w.pass().unwrap_err(), YOURS);
    drop(w);
    assert!(!d.0.borrow().down);
}

#[test]
fn it_presses_and_types_nowhere_else() {
    let d = desk();
    d.0.borrow_mut().lid = Some([400.0, 300.0, 600.0, 300.0]);
    let e = play(&d, &steps()).unwrap_err();
    assert!(e.why.contains("covered") || e.why == OVER, "{}", e.why);
    assert!(d.0.borrow().pressed.is_empty());

    let d = desk();
    d.0.borrow_mut().front = false;
    assert_eq!(play(&d, &steps()).unwrap_err().why, AWAY);
    assert_eq!(d.0.borrow().typed, "");

    let d = desk();
    d.0.borrow_mut().then = Some((40, |d| d.place[0] += 50.0));
    assert_eq!(play(&d, &steps()).unwrap_err().why, GONE);
}

#[test]
fn some_programs_are_closed_to_it() {
    for p in [
        "PowerShell.exe",
        "wt.exe",
        "regedit.exe",
        "keepassxc.exe",
        "",
    ] {
        let d = desk();
        d.0.borrow_mut().program = p.into();
        assert!(play(&d, &steps()).is_err(), "{p}");
        assert!(d.0.borrow().way.is_empty() && !d.0.borrow().raised, "{p}");
    }
}

#[test]
fn a_window_that_asks_for_a_password_is_left_alone() {
    let d = desk();
    d.0.borrow_mut().parts[1].field.as_mut().unwrap().sort = "password".into();
    let e = play(&d, &steps()).unwrap_err();
    assert_eq!((e.step, e.person), (2, true), "{}", e.why);
    assert_eq!(d.0.borrow().typed, "");
}

// Wants the same button again and again.
struct Eager;

impl Eyes for Eager {
    fn find(&mut self, _: &View, _: &str) -> Result<Option<[f32; 2]>, String> {
        Ok(None)
    }

    fn next(&mut self, _: &View, _: &Ask) -> Result<Next, String> {
        Ok(Next::Do(Step::new(Act::Click, "Start", "")))
    }
}

#[test]
fn a_short_press_of_esc_ends_the_planning_for_good() {
    let d = desk();
    d.0.borrow_mut().then = Some((50, |d| d.esc = true));
    let mut w = d.window().unwrap();
    let e = plan(&mut w, &mut Eager, "anything", &Watch::default());
    assert_eq!(e.unwrap_err(), YOURS);
    d.0.borrow_mut().esc = false;
    assert_eq!(w.pass().unwrap_err(), YOURS);
    assert!(d.0.borrow().waits == 50 && d.0.borrow().pressed.is_empty());
}
