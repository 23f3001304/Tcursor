use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::super::window_tests::TestWindow;
use super::board::{Board, Easel, Over, BEAT};
use super::*;

const SOON: Duration = Duration::from_secs(4);

fn heard() -> (OnPicture, Receiver<Option<TargetPicture>>) {
    let (tell, news) = channel();
    let show = move |p: Option<TargetPicture>| {
        let _ = tell.send(p);
    };
    (Box::new(show), news)
}

fn dot(shade: u8) -> TargetPicture {
    TargetPicture {
        bgra: vec![shade; 4],
        w: 1,
        h: 1,
    }
}

struct Dot(u8);

impl Easel for Dot {
    fn read(&mut self) -> Option<TargetPicture> {
        Some(dot(self.0))
    }
}

#[test]
fn a_frame_is_halved_until_it_would_be_too_small() {
    assert_eq!(shrink::halvings(2560, 640), 2);
    assert_eq!(shrink::halvings(1920, 640), 1);
    assert_eq!(shrink::halvings(3840, 640), 2);
    assert_eq!(shrink::halvings(640, 640), 0);
    assert_eq!(shrink::halvings(300, 640), 0);
}

#[test]
fn a_burst_of_frames_is_thinned_out_but_its_last_one_always_comes() {
    let (show, news) = heard();
    let board = Arc::new(Board::<Dot>::new());
    let shows = std::thread::spawn({
        let board = board.clone();
        move || board.show(Changes::new(show))
    });
    for shade in 1..=100 {
        board.change(|d| *d = Some(Dot(shade)));
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut seen = vec![];
    while let Ok(Some(p)) = news.recv_timeout(BEAT * 6) {
        seen.push(p.bgra[0]);
    }
    assert_eq!(seen.last(), Some(&100));
    assert!(seen.len() < 40, "{} pictures", seen.len());
    board.change(|_| {});
    assert!(news.recv_timeout(BEAT * 6).is_err(), "the same one again");
    board.end(Over::Stopped);
    shows.join().unwrap();
    assert!(news.recv().is_err(), "nothing after it was stopped");
}

#[test]
fn a_target_that_goes_away_leaves_its_last_picture_and_then_says_so() {
    let (show, news) = heard();
    let board = Board::<Dot>::new();
    board.change(|d| *d = Some(Dot(7)));
    board.end(Over::Gone);
    board.show(Changes::new(show));
    assert_eq!(news.recv(), Ok(Some(dot(7))));
    assert_eq!(news.recv(), Ok(None));
}

#[test]
fn nothing_is_shown_of_a_window_that_is_not_there() {
    let (show, _news) = heard();
    assert!(start(&TargetId::Window(0xdead_beef), 640, show).is_err());
}

#[test]
fn a_window_is_shown_live_and_ends_with_it() {
    let window = TestWindow::open(700, 500);
    let (show, news) = heard();
    let Ok(look) = gpu::Look::open(&window.target(), 320) else {
        eprintln!("no window capture here, skipping");
        return;
    };
    let look = look.shown_to(Changes::new(show));
    let Ok(Some(first)) = news.recv_timeout(SOON) else {
        eprintln!("no pictures of a window here, skipping");
        return;
    };
    let b = target::get_target_bounds(window.target().as_arg().as_deref());
    assert_eq!((first.w, first.h), (b.w >> 1, b.h >> 1));
    assert_eq!(first.bgra.len(), (first.w * first.h * 4) as usize);
    window.repaint();
    let next = news.recv_timeout(SOON).expect("a change");
    assert_ne!(next, Some(first));
    drop(window);
    while news.recv_timeout(SOON).expect("the end").is_some() {}
    drop(look);
    assert!(news.recv().is_err());
}

#[test]
fn stills_stand_in_where_there_is_no_live_capture() {
    let window = TestWindow::open(700, 500);
    let (show, news) = heard();
    let look = stills::start(window.target(), 320, Changes::new(show));
    let mut seen = vec![];
    let until = Instant::now() + SOON;
    while seen.len() < 2 && Instant::now() < until {
        window.listen();
        seen.extend(news.try_iter().flatten());
        if seen.len() == 1 {
            window.repaint();
        }
    }
    drop(look);
    let [first, second] = &seen[..] else {
        eprintln!("no stills of a window here, skipping");
        return;
    };
    assert_eq!((first.w, second.w), (320, 320));
    assert_ne!(first, second);
    while !matches!(news.try_recv(), Err(TryRecvError::Disconnected)) {
        assert!(Instant::now() < until + SOON, "still running");
        window.listen();
    }
}
