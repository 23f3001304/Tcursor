use super::*;
use crate::objects::fake::{thing, Place, BREAKS};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

fn told() -> (Tell, Receiver<State>) {
    let (to, from) = channel();
    let to = Mutex::new(to);
    let tell = move |s: State| drop(to.lock().unwrap().send(s));
    (Arc::new(tell), from)
}

// The last word: nothing is being looked for any more.
fn end(from: &Receiver<State>) -> State {
    let mut last = State::default();
    while let Ok(s) = from.recv_timeout(Duration::from_secs(20)) {
        let over = s.now.is_none();
        last = s;
        if over && from.recv_timeout(Duration::from_millis(400)).is_err() {
            break;
        }
    }
    last
}

#[test]
fn everything_that_is_missing_is_found_one_after_the_other() {
    let Some(p) = Place::new("desk").with(30, |_| Some((160.0, 90.0))) else {
        return;
    };
    let (desk, (tell, from)) = (Arc::new(Desk::default()), told());
    let mut two = thing((160.0, 80.0), 0, 1000);
    two.id = "o2".into();
    let mut lost = thing((160.0, 90.0), 0, 1000);
    (lost.id, lost.points) = ("o3".into(), vec![BREAKS]);
    let all = vec![thing((160.0, 90.0), 0, 1000), two, lost];
    let first = desk.want(
        p.0.clone(),
        p.1.folder.clone(),
        all.clone(),
        None,
        tell.clone(),
    );
    assert!(first.found.is_empty());
    let last = end(&from);
    assert_eq!(last.found, ["o1", "o2"]);
    assert_eq!(
        last.trouble,
        [("o3".to_string(), "It is broken.".to_string())]
    );

    // What was given up is only looked for again when somebody asks for it.
    let same = desk.want(
        p.0.clone(),
        p.1.folder.clone(),
        all.clone(),
        None,
        tell.clone(),
    );
    assert!(same.now.is_none() && from.recv_timeout(Duration::from_millis(300)).is_err());
    desk.want(
        p.0.clone(),
        p.1.folder.clone(),
        all,
        Some("o3".into()),
        tell,
    );
    assert_eq!(end(&from).trouble.len(), 1);
}

#[test]
fn one_that_is_changed_meanwhile_is_begun_again() {
    let Some(p) = Place::new("desk-change").with(90, |i| Some((60.0 + i as f32, 90.0))) else {
        return;
    };
    let (desk, (tell, from)) = (Arc::new(Desk::default()), told());
    let want = |o: Object| {
        desk.want(p.0.clone(), p.1.folder.clone(), vec![o], None, tell.clone());
    };
    want(thing((60.0, 90.0), 0, 3000));
    while !from.recv().unwrap().now.is_some_and(|b| b.now.part > 0.05) {}
    let other = thing((62.0, 92.0), 0, 3000);
    want(other.clone());
    let last = end(&from);
    assert_eq!((last.found, last.trouble), (vec!["o1".to_string()], vec![]));
    assert!(file(&p.1, &other).exists());
}

#[test]
fn a_stop_is_remembered() {
    let Some(p) = Place::new("desk-stop").with(90, |i| Some((60.0 + i as f32, 90.0))) else {
        return;
    };
    let (desk, (tell, from)) = (Arc::new(Desk::default()), told());
    let all = vec![thing((60.0, 90.0), 0, 3000)];
    desk.want(p.0.clone(), p.1.folder.clone(), all, None, tell);
    while !from.recv().unwrap().now.is_some_and(|b| b.now.part > 0.05) {}
    desk.stop();
    let last = end(&from);
    assert_eq!(last.trouble, [("o1".to_string(), STOPPED.to_string())]);
}

#[test]
fn the_time_that_is_left_comes_from_the_pictures_alone() {
    let (from, s) = (Instant::now(), Duration::from_secs);
    let mut pace = Pace::default();
    // Twenty seconds of loading, then a tenth of the work every two seconds.
    assert_eq!(pace.left(from, 0.0), None);
    assert_eq!(pace.left(from + s(20), 0.1), None);
    assert_eq!(pace.left(from + s(22), 0.2), None, "too early to say");
    assert_eq!(pace.left(from + s(24), 0.3), Some(14));
    assert_eq!(pace.left(from + s(38), 1.0), Some(0));
}
