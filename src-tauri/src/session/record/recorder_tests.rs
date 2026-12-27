use super::*;

#[test]
fn idle_recorder_is_neither_recording_nor_busy() {
    let r = Recorder::default();
    assert!(!r.is_recording());
    assert!(!r.is_busy());
}

#[test]
fn stopping_alone_is_busy_but_not_recording() {
    let r = Recorder::default();
    r.stopping.store(true, Ordering::SeqCst);
    assert!(!r.is_recording());
    assert!(r.is_busy());
}

#[test]
fn a_take_that_is_starting_is_busy_and_asking_never_waits_for_it() {
    let r = Arc::new(Recorder::default());
    let (held, let_go) = (std::sync::mpsc::channel(), std::sync::mpsc::channel::<()>());
    let starting = std::thread::spawn({
        let r = r.clone();
        move || {
            let _lock = r.inner.lock().unwrap();
            held.0.send(()).unwrap();
            let _ = let_go.1.recv();
        }
    });
    held.1.recv().unwrap();
    let (told, answer) = std::sync::mpsc::channel();
    let asking = std::thread::spawn({
        let r = r.clone();
        move || told.send(r.is_busy())
    });
    let said = answer.recv_timeout(std::time::Duration::from_secs(2));
    drop(let_go.0);
    starting.join().unwrap();
    asking.join().unwrap().unwrap();
    assert_eq!(said, Ok(true));
    assert!(!r.is_busy());
}
