use super::{All, Desk, Now, State, FOLDER, IN_USE, WAIT};
use crate::card::turn::{seeing, With};
use crate::packs::fake::{needing, pack, zip, Folder};
use crate::packs::{Pack, Place};
use crate::process::fake_http::{Answer, Fake};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LONG: Duration = Duration::from_secs(20);

struct Room {
    desk: Arc<Desk>,
    told: Receiver<Now>,
    folder: Folder,
}

fn room(name: &str, all: Vec<&'static Pack>) -> Room {
    let folder = Folder::new(name);
    let (tell, told) = channel();
    let tell = Mutex::new(tell);
    let place = Place {
        own: folder.0.join("own"),
    };
    let tell = Box::new(move |now| drop(tell.lock().unwrap().send(now)));
    Room {
        desk: Desk::new(place, all.leak(), tell),
        told,
        folder,
    }
}

impl Room {
    fn state(&self, key: &str) -> State {
        let all = self.desk.all();
        all.packs.iter().find(|l| l.key == key).unwrap().state
    }

    // Waits for the first answer that is as it should be.
    fn until(&self, right: impl Fn(&All) -> bool) -> All {
        loop {
            match self.told.recv_timeout(LONG).expect("it never came to that") {
                Now::All(all) if right(&all) => return all,
                _ => {}
            }
        }
    }
}

fn at(all: &All, key: &str) -> State {
    all.packs.iter().find(|l| l.key == key).unwrap().state
}

fn body(n: u8) -> Vec<u8> {
    (0..300_000u32).map(|i| (i * 7 % 251) as u8 ^ n).collect()
}

#[test]
fn what_is_asked_for_comes_one_after_the_other_with_what_it_needs() {
    let (a, b) = (body(1), body(2));
    let f = Fake::files(vec![("a.bin", a.clone()), ("b.bin", b.clone())], None);
    let small = pack("small", &f.host, &[("a.bin", "x/a.bin", &a)]);
    let needs = Box::leak(vec![small].into_boxed_slice());
    let large = needing("large", &f.host, &[("b.bin", "x/b.bin", &b)], needs);
    let r = room("desk-queue", vec![large, small]);
    assert_eq!(r.state("large"), State::Missing);
    r.desk.fetch("large").unwrap();
    let all = r.until(|a| at(a, "large") == State::Ready && at(a, "small") == State::Ready);
    assert_eq!(all.packs[0].have, all.packs[0].bytes);
    let asked: Vec<_> = f.asked().iter().map(|a| a.head.clone()).collect();
    assert!(asked[0].contains("a.bin") && asked[1].contains("b.bin"));
    assert!(r.desk.fetch("nonsense").is_err());

    // What is there is not asked for again.
    r.desk.fetch("large").unwrap();
    assert_eq!(f.asked().len(), 2);
}

#[test]
fn one_that_fails_says_why_and_takes_what_needs_it_along() {
    let (a, b, c) = (body(1), body(2), body(3));
    let f = Fake::files(vec![("b.bin", b.clone()), ("c.bin", c.clone())], None);
    let gone = pack("gone", &f.host, &[("a.bin", "x/a.bin", &a)]);
    let needs = Box::leak(vec![gone].into_boxed_slice());
    let above = needing("above", &f.host, &[("b.bin", "x/b.bin", &b)], needs);
    let other = pack("other", &f.host, &[("c.bin", "x/c.bin", &c)]);
    let r = room("desk-fails", vec![gone, above, other]);
    r.desk.fetch("above").unwrap();
    r.desk.fetch("other").unwrap();
    let all = r.until(|a| at(a, "other") == State::Ready);
    assert_eq!(at(&all, "gone"), State::Failed);
    assert!(!all.packs[0].why.is_empty());
    assert_eq!(at(&all, "above"), State::Missing);
}

#[test]
fn a_stop_ends_the_one_that_comes_and_the_one_that_waits() {
    let (a, b) = (vec![5u8; 8_000_000], body(2));
    let whole = a.clone();
    let (open, gate) = channel::<()>();
    let gate = Mutex::new(gate);
    // The rest of the file comes only after somebody has pressed Stop.
    let f = Fake::new(move |nth, _| {
        if nth > 0 {
            let _ = gate.lock().unwrap().recv_timeout(LONG);
        }
        Answer {
            cut: (nth == 0).then_some(3_000_000),
            ..Answer::new(200, whole.clone())
        }
    });
    let one = pack("one", &f.host, &[("a.bin", "x/a.bin", &a)]);
    let two = pack("two", &f.host, &[("b.bin", "x/b.bin", &b)]);
    let r = room("desk-stop", vec![one, two]);
    r.desk.fetch("one").unwrap();
    r.desk.fetch("two").unwrap();
    r.until(|a| at(a, "one") == State::Fetching);
    assert_eq!(r.state("two"), State::Waiting);
    assert_eq!(r.desk.remove("two").unwrap_err(), WAIT);
    r.desk.stop("two");
    assert_eq!(r.state("two"), State::Missing);
    r.desk.stop("one");
    open.send(()).unwrap();
    let all = r.until(|a| at(a, "one") != State::Fetching);
    assert!(matches!(at(&all, "one"), State::Part | State::Missing));
    assert!(all.packs[0].why.is_empty(), "a stop is no fault");
}

#[test]
fn a_program_that_two_share_stays_until_the_last_one_goes() {
    let engine = zip(&[("sd-cli.cmd", b"@exit")]);
    let (a, b) = (body(1), body(2));
    let has = vec![
        ("e.zip", engine.clone()),
        ("a.bin", a.clone()),
        ("b.bin", b.clone()),
    ];
    let f = Fake::files(has, None);
    let e = ("e.zip", "engine", &engine[..]);
    let small = pack("small", &f.host, &[e, ("a.bin", "x/a.bin", &a)]);
    let large = pack("large", &f.host, &[e, ("b.bin", "x/b.bin", &b)]);
    let r = room("desk-share", vec![small, large]);
    r.desk.fetch("small").unwrap();
    let all = r.until(|a| at(a, "small") == State::Ready);
    // The program alone says nothing about the other one.
    assert_eq!((at(&all, "large"), all.packs[1].have), (State::Missing, 0));
    r.desk.fetch("large").unwrap();
    r.until(|a| at(a, "large") == State::Ready);

    r.desk.remove("small").unwrap();
    assert_eq!(r.state("small"), State::Missing);
    assert_eq!(r.state("large"), State::Ready);
    r.desk.remove("large").unwrap();
    assert!(!r.folder.0.join("own/models").exists());
}

#[test]
fn nothing_is_removed_or_moved_while_a_model_works() {
    let a = body(1);
    let f = Fake::files(vec![("a.bin", a.clone())], None);
    let one = pack("one", &f.host, &[("a.bin", "x/a.bin", &a)]);
    let r = room("desk-use", vec![one]);
    r.desk.fetch("one").unwrap();
    r.until(|a| at(a, "one") == State::Ready);
    let own = r.folder.0.join("own");
    let used = seeing(&own, With::Others, &mut || Ok(())).unwrap();
    assert_eq!(r.desk.remove("one").unwrap_err(), IN_USE);
    let to = r.folder.0.join("elsewhere");
    std::fs::create_dir_all(&to).unwrap();
    assert_eq!(r.desk.shift(&to).unwrap_err(), IN_USE);
    drop(used);

    r.desk.shift(&to).unwrap();
    let all = r.until(|a| !a.moving);
    assert_eq!(all.folder, to.join("TCursor models"));
    assert_eq!((at(&all, "one"), all.why.as_str()), (State::Ready, ""));
    assert!(all.folder.join("x/a.bin").exists() && !own.join("models").exists());
    // And back to where it was, which is remembered as the usual place.
    r.desk.shift(&own.join("models")).unwrap();
    let all = r.until(|a| !a.moving);
    assert_eq!(all.folder, own.join("models"));
    r.desk.stop(FOLDER);
}
