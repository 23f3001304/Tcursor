use super::life::Reel;
use super::sheet::{self, Sheet, HOP, OPENING, SIZE, WAVES};
use super::*;
use crate::ports::system::{IconHandle, SystemPort};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;

fn apart(a: &[u8], b: &[u8]) -> f64 {
    let sum: u64 = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u64).sum();
    sum as f64 / a.len() as f64
}

#[test]
fn every_picture_shows_something_and_the_recording_one_too() {
    let sheet = Sheet::open().expect("the sheet has the size that is written here");
    for n in OPENING.start..HOP.end {
        let px = sheet.picture(n);
        assert_eq!(px.len(), (SIZE * SIZE * 4) as usize);
        let seen = px.chunks_exact(4).filter(|p| p[3] > 200).count();
        assert!(seen > 150, "picture {n} has {seen} pixels");
    }
    let (px, side) = sheet::recording().unwrap();
    assert_eq!(sheet::scaled(px, side, 40).unwrap().len(), 40 * 40 * 4);
}

#[test]
fn the_waves_go_round_without_a_jump_and_the_others_join_them() {
    let sheet = Sheet::open().unwrap();
    let step = |a: usize, b: usize| apart(&sheet.picture(a), &sheet.picture(b));
    let widest = WAVES.skip(1).map(|n| step(n - 1, n)).fold(0.0, f64::max);
    assert!(widest > 0.2, "the waves stand still: {widest}");
    for (from, to) in [
        (WAVES.end - 1, WAVES.start),
        (OPENING.end - 1, WAVES.start),
        (HOP.end - 1, WAVES.start),
        (WAVES.start, HOP.start),
    ] {
        let jump = step(from, to);
        assert!(jump <= widest * 1.5, "{from} to {to}: {jump}, not {widest}");
    }
}

#[test]
fn the_opening_comes_once_and_then_the_waves_go_round() {
    let mut reel = Reel::from(0);
    let seen: Vec<_> = (0..WAVES.end + 2).map(|_| reel.next()).collect();
    let mut want: Vec<_> = (0..WAVES.end).collect();
    want.extend([WAVES.start, WAVES.start + 1]);
    assert_eq!(seen, want);
}

#[test]
fn a_hop_waits_for_the_sun_to_be_home_but_not_for_long() {
    for before in [1, 10, 71] {
        let mut reel = Reel::from(WAVES.start);
        for _ in 0..before {
            reel.next();
        }
        reel.hop();
        let seen: Vec<_> = (0..60).map(|_| reel.next()).collect();
        let at = seen.iter().position(|n| *n == HOP.start).expect("a hop");
        assert!(at <= 18, "after {at} pictures");
        assert_eq!(seen[at..at + 20], HOP.collect::<Vec<_>>()[..]);
        assert_eq!(seen[at + 20..at + 23], [52, 53, 54]);
    }
}

#[test]
fn only_an_export_that_got_to_its_end_makes_the_sun_hop() {
    assert!(worked(100, None));
    assert!(!worked(40, None));
    assert!(!worked(99, Some(100)));
    assert!(!worked(0, None));
}

struct Taskbar {
    made: Mutex<isize>,
    shown: Mutex<Sender<isize>>,
    still: bool,
}

impl SystemPort for Taskbar {
    fn primary_refresh_hz(&self) -> u32 {
        60
    }

    fn os_prefers_dark(&self) -> bool {
        false
    }

    fn exclude_from_capture(&self, _: WindowHandle, _: bool) -> bool {
        true
    }

    fn animations(&self) -> bool {
        !self.still
    }

    fn make_icon(&self, rgba: &[u8], size: u32) -> Option<IconHandle> {
        assert_eq!(rgba.len(), (size * size * 4) as usize);
        let mut made = self.made.lock().unwrap();
        *made += 1;
        Some(IconHandle(*made))
    }

    fn show_icon(&self, _: WindowHandle, icon: IconHandle) -> bool {
        self.shown.lock().unwrap().send(icon.0).is_ok()
    }
}

const RED: isize = 1;

#[test]
fn it_moves_until_a_recording_starts_and_again_after_it() {
    let (tell, shown) = channel();
    let taskbar = Taskbar {
        made: Mutex::new(0),
        shown: Mutex::new(tell),
        still: false,
    };
    let life = Life::new();
    std::thread::scope(|s| {
        s.spawn(|| life.show(&taskbar, WindowHandle(1), 32));
        let next = || shown.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!([next(), next(), next()].windows(2).all(|p| p[0] != p[1]));
        life.change(|m| m.recording = true);
        while next() != RED {}
        let quiet = shown.recv_timeout(Duration::from_millis(400));
        assert!(quiet.is_err(), "it stands still during a recording");
        life.change(|m| m.recording = false);
        assert_ne!(next(), RED);
        assert_ne!(next(), RED);
        drop(shown);
    });
}

#[test]
fn it_stands_still_where_nothing_may_move() {
    for (still, moves) in [(true, true), (false, false)] {
        let (tell, shown) = channel();
        let taskbar = Taskbar {
            made: Mutex::new(0),
            shown: Mutex::new(tell),
            still,
        };
        let life = Life::new();
        life.change(|m| m.moves = moves);
        std::thread::scope(|s| {
            s.spawn(|| life.show(&taskbar, WindowHandle(1), 32));
            assert!(shown.recv_timeout(Duration::from_secs(3)).is_ok());
            assert!(shown.recv_timeout(Duration::from_millis(400)).is_err());
            drop(shown);
            life.change(|m| m.recording = true);
        });
    }
}
