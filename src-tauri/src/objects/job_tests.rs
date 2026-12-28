use super::*;
use crate::edit::object::Kind;
use crate::objects::fake::{thing, Place};
use crate::objects::fetch::{Pack, FINDING};
use crate::objects::film::{Seen, ShapeFilm};
use crate::objects::watch::{RECORDING, STOPPED};
use crate::session::record::keep::claim::Claim;
use crate::shoot::eyes::{engine, pack};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

fn still(_: usize) -> Option<(f32, f32)> {
    Some((160.0, 90.0))
}

#[test]
fn an_object_is_found_once_and_kept() {
    let Some(p) = Place::new("job").with(30, still) else {
        return;
    };
    let o = thing((160.0, 90.0), 0, 1000);
    assert_eq!(missing(&p.1, std::slice::from_ref(&o)).len(), 1);
    find(&p.0, &p.1, &o, &Watch::default()).unwrap();
    assert!(missing(&p.1, std::slice::from_ref(&o)).is_empty());
    let mut f = ShapeFilm::open(&file(&p.1, &o)).unwrap();
    assert!(matches!(f.picture(0), Some(Seen::Sheet(_))));

    // Another name changes nothing, another place does.
    let named = Object {
        name: "Sun".into(),
        ..o.clone()
    };
    let moved = thing((20.0, 20.0), 0, 1000);
    assert!(missing(&p.1, &[named]).is_empty());
    assert_eq!(missing(&p.1, std::slice::from_ref(&moved)).len(), 1);
    tidy(&p.1, &[moved]);
    assert_eq!(missing(&p.1, &[o]).len(), 1, "its shape went");
}

#[test]
fn without_the_models_a_box_still_works() {
    let Some(mut p) = Place::new("job-box").with(30, still) else {
        return;
    };
    p.0.pack = &FINDING;
    let o = thing((160.0, 90.0), 0, 1000);
    let why = find(&p.0, &p.1, &o, &Watch::default()).unwrap_err();
    assert!(why.contains("176 MB"), "{why}");
    let card = Object {
        kind: Kind::Box,
        rect: Some([0.4, 0.3, 0.2, 0.4]),
        ..o
    };
    find(&p.0, &p.1, &card, &Watch::default()).unwrap();
}

#[test]
fn nothing_is_looked_for_while_a_recording_runs() {
    let Some(p) = Place::new("job-take").with(30, still) else {
        return;
    };
    let take = p.0.takes.join("one");
    std::fs::create_dir_all(&take).unwrap();
    let running = Claim::take(&take).unwrap();
    let o = thing((160.0, 90.0), 0, 1000);
    let now = || find(&p.0, &p.1, &o, &Watch::default());
    assert_eq!(now().unwrap_err(), RECORDING);
    running.release();
    assert_eq!(now(), Ok(()));
}

#[test]
fn a_stop_leaves_nothing_half_done() {
    let Some(p) = Place::new("job-stop").with(60, |i| Some((60.0 + i as f32, 90.0))) else {
        return;
    };
    let stop = Arc::new(AtomicBool::new(false));
    let now = stop.clone();
    let tell = move |n: crate::objects::watch::Now| {
        if n.part > 0.3 {
            now.store(true, Ordering::Relaxed);
        }
    };
    let o = thing((60.0, 90.0), 0, 2000);
    let done = find(&p.0, &p.1, &o, &Watch::new(tell, stop));
    assert_eq!(done.unwrap_err(), STOPPED);
    let left = std::fs::read_dir(p.1.objects()).unwrap().count();
    assert_eq!((left, missing(&p.1, &[o]).len()), (0, 1));
}

#[test]
fn a_pack_of_nothing_is_always_there() {
    static NONE: Pack = Pack {
        key: "none",
        files: &[],
    };
    let mut p = Place::new("job-none");
    assert!(p.0.has_models());
    p.0.pack = &FINDING;
    assert!(!p.0.has_models());
    p.0.pack = &NONE;
    assert!(p.0.has_models());
}

#[test]
fn the_models_can_be_removed_but_not_while_they_are_used() {
    let p = Place::new("job-gone");
    p.0.remove_models().unwrap();
    std::fs::create_dir_all(&p.0.models).unwrap();
    std::fs::write(p.0.models.join("half.part"), "x").unwrap();
    let used = seeing(p.0.beside_models(), With::Others, &mut || Ok(())).unwrap();
    assert_eq!(p.0.remove_models().unwrap_err(), IN_USE);
    drop(used);
    p.0.remove_models().unwrap();
    assert!(!p.0.models.exists() && p.0.beside_models().exists());
}

// The model that understands pictures fills the card, so nothing is looked for beside it.
#[test]
fn it_waits_until_a_demo_is_filmed() {
    let Some(p) = Place::new("job-turn").with(30, still) else {
        return;
    };
    let mut large = Some(seeing(p.0.beside_models(), With::Nobody, &mut || Ok(())).unwrap());
    let said = Arc::new(Mutex::new(Vec::new()));
    let told = said.clone();
    let w = Watch::new(
        move |now| told.lock().unwrap().push(now.line),
        Arc::new(AtomicBool::new(false)),
    );
    let o = thing((160.0, 90.0), 0, 1000);
    std::thread::scope(|s| {
        let found = s.spawn(|| find(&p.0, &p.1, &o, &w));
        while !said.lock().unwrap().iter().any(|l| l.contains("demo")) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(!found.is_finished());
        large.take();
        found.join().unwrap().unwrap();
    });
}

#[test]
fn both_programs_that_see_take_their_turn_in_the_same_place() {
    let other = engine::beside(&pack::folder());
    assert_eq!(Bench::of_user().beside_models(), other);
}
