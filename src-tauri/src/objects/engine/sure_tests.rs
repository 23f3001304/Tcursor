use super::*;
use std::cell::RefCell;
use std::rc::Rc;

const BROKEN: &str = "the card gave up";

// Eyes that stop working after so many pictures.
struct Few(usize);

impl Eyes for Few {
    fn look(&mut self, _: &[u8], _: bool) -> Result<Told, String> {
        self.0 = self.0.checked_sub(1).ok_or(BROKEN)?;
        Ok(Told::Nothing)
    }
}

// How many pictures each of the two can do. The list holds what was loaded.
fn sure(card: Option<usize>, other: usize) -> (Result<Sure, String>, Rc<RefCell<Vec<bool>>>) {
    let loaded = Rc::new(RefCell::new(Vec::new()));
    let seen = loaded.clone();
    let begin = move |on_card: bool| -> Result<Box<dyn Eyes>, String> {
        seen.borrow_mut().push(on_card);
        match on_card {
            true => Ok(Box::new(Few(card.ok_or(BROKEN)?))),
            false => Ok(Box::new(Few(other))),
        }
    };
    (Sure::begin(true, Box::new(begin)), loaded)
}

#[test]
fn a_card_that_works_is_kept() {
    let (s, loaded) = sure(Some(3), 0);
    let mut s = s.unwrap();
    assert!((0..3).all(|i| s.look(&[], i == 0).is_ok()));
    assert_eq!(*loaded.borrow(), [true]);
}

#[test]
fn the_processor_steps_in_where_the_card_cannot() {
    for card in [None, Some(0)] {
        let (s, loaded) = sure(card, 2);
        let mut s = s.unwrap();
        assert!(s.look(&[], true).is_ok() && s.look(&[], false).is_ok());
        assert_eq!(*loaded.borrow(), [true, false]);
    }
}

#[test]
fn in_the_middle_it_says_so_instead_of_forgetting() {
    let (s, loaded) = sure(Some(1), 5);
    let mut s = s.unwrap();
    assert!(s.look(&[], true).is_ok());
    assert_eq!(s.look(&[], false), Err(BROKEN.into()));
    assert_eq!(*loaded.borrow(), [true]);
    assert!(s.look(&[], true).is_ok(), "a new beginning may change over");
}

#[test]
fn when_neither_works_the_last_reason_is_given() {
    let none = |_: bool| -> Result<Box<dyn Eyes>, String> { Err(BROKEN.into()) };
    assert_eq!(Sure::begin(true, Box::new(none)).err().unwrap(), BROKEN);
}
