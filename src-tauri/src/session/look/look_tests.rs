use super::*;
use crate::ports::capture::{CaptureGeometry, CaptureRequest, CaptureTarget, VideoSink};
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::async_runtime::block_on;

fn dot(shade: u8) -> TargetPicture {
    TargetPicture {
        bgra: vec![shade; 4],
        w: 1,
        h: 1,
    }
}

#[derive(Default)]
struct Camera {
    shows: Mutex<Vec<OnPicture>>,
    live: Arc<AtomicUsize>,
}

struct Running(Arc<AtomicUsize>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Camera {
    fn show(&self, look: usize, picture: Option<TargetPicture>) {
        (self.shows.lock().unwrap()[look])(picture);
    }

    fn live(&self) -> usize {
        self.live.load(Ordering::SeqCst)
    }
}

impl CapturePort for Camera {
    fn list_targets(&self) -> Vec<CaptureTarget> {
        vec![]
    }

    fn bounds(&self, _target: &TargetId) -> CaptureGeometry {
        unreachable!()
    }

    fn start(&self, _: CaptureRequest) -> Result<(Box<dyn VideoSink>, CaptureGeometry), String> {
        unreachable!()
    }

    fn live(&self, target: &TargetId, _: u32, show: OnPicture) -> Result<Box<dyn Send>, String> {
        if *target != TargetId::Primary {
            return Err("gone".into());
        }
        self.shows.lock().unwrap().push(show);
        self.live.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Running(self.live.clone())))
    }
}

fn open(session: &LookSession, camera: &Camera, id: u64) -> Result<(), String> {
    session.open(id, camera, &TargetId::Primary, 640)
}

fn next(session: &LookSession, id: u64) -> Option<TargetPicture> {
    session.newest(id).and_then(|n| block_on(n.next()))
}

#[test]
fn only_the_newest_picture_is_fetched_and_every_one_once() {
    let (session, camera) = (LookSession::default(), Camera::default());
    open(&session, &camera, 1).unwrap();
    for shade in [1, 2, 3] {
        camera.show(0, Some(dot(shade)));
    }
    assert_eq!(next(&session, 1), Some(dot(3)));
    camera.show(0, Some(dot(4)));
    assert_eq!(next(&session, 1), Some(dot(4)));
}

#[test]
fn someone_who_waits_is_told_when_the_target_goes_away() {
    let (session, camera) = (LookSession::default(), Camera::default());
    open(&session, &camera, 1).unwrap();
    std::thread::scope(|s| {
        let waits = s.spawn(|| next(&session, 1));
        camera.show(0, None);
        assert_eq!(waits.join().unwrap(), None);
    });
}

#[test]
fn a_new_look_ends_the_old_one_and_an_older_one_never_comes_back() {
    let (session, camera) = (LookSession::default(), Camera::default());
    open(&session, &camera, 5).unwrap();
    open(&session, &camera, 7).unwrap();
    assert_eq!(camera.live(), 1);
    assert_eq!(next(&session, 5), None);
    assert!(open(&session, &camera, 6).is_err());
    session.close(5);
    session.close(6);
    assert_eq!(camera.live(), 1);
    camera.show(1, Some(dot(9)));
    assert_eq!(next(&session, 7), Some(dot(9)));
    session.close(7);
    assert_eq!(camera.live(), 0);
}

#[test]
fn a_look_that_was_closed_before_it_opened_stays_closed() {
    let (session, camera) = (LookSession::default(), Camera::default());
    session.close(3);
    assert!(open(&session, &camera, 3).is_err());
    assert_eq!(camera.live(), 0);
    open(&session, &camera, 4).unwrap();
    assert_eq!(camera.live(), 1);
}

#[test]
fn a_target_that_cannot_be_shown_says_why() {
    let (session, camera) = (LookSession::default(), Camera::default());
    let gone = session.open(1, &camera, &TargetId::Window(1), 640);
    assert_eq!(gone, Err("gone".into()));
    assert_eq!(next(&session, 1), None);
}
