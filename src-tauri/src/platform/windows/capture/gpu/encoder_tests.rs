use super::super::pool::Pool;
use super::super::rig::{Rig, RED};
use super::*;
use crate::export::pipeline::ffio::{probe_dims, probe_frame_count};
use std::time::Instant;

fn with_worker(work: impl FnOnce(Receiver<Sent>, Arc<Desk>) + Send + 'static) -> Encoder {
    let (pictures, asked) = channel();
    let desk = Arc::new(Desk::default());
    let its = desk.clone();
    let worker = std::thread::spawn(move || {
        work(asked, its);
        Ok(())
    });
    Encoder {
        pictures,
        desk,
        worker: Some(worker),
        sent: 0,
    }
}

fn picture() -> Arc<Picture> {
    Arc::new(Picture::blank())
}

#[test]
fn an_encoder_that_quits_before_taking_a_picture_is_an_error_not_a_wait() {
    let mut encoder = with_worker(|_asked, desk| {
        std::thread::sleep(Duration::from_millis(50));
        desk.tell(|p| p.ended = Some("no session left".into()));
    });
    let from = Instant::now();
    let e = encoder.send(picture(), 0).unwrap_err().to_string();
    assert!(e.contains("no session left"), "{e}");
    assert!(from.elapsed() < Duration::from_secs(5));
}

#[test]
fn an_encoder_that_never_answers_is_given_up() {
    let mut encoder = with_worker(|asked, _desk| {
        let _ = asked.recv();
        std::thread::sleep(Duration::from_millis(400));
    });
    let wait = Duration::from_millis(100);
    let e = encoder.hand_over(picture(), 0, wait).unwrap_err();
    assert_eq!(e.to_string(), ENCODER_STUCK);
}

#[test]
fn an_encoder_that_quits_later_is_told_on_the_next_picture() {
    let mut encoder = with_worker(|asked, desk| {
        let _ = asked.recv();
        desk.tell(|p| p.taken = 1);
        let _ = asked.recv();
        desk.tell(|p| p.ended = Some("the card was reset".into()));
    });
    assert!(encoder.send(picture(), 0).is_ok());
    let e = encoder.send(picture(), 1).unwrap_err().to_string();
    assert!(e.contains("the card was reset"), "{e}");
}

#[test]
fn the_processor_can_encode_when_the_card_will_not() {
    let Some(rig) = Rig::new("software") else {
        return;
    };
    let spec = rig.cap.enc.clone();
    let software = KINDS[2];
    assert!(!software.hardware);
    let pool = Pool::new(&rig.cap.gfx.device, (640, 360));
    let mut encoder = Encoder::start(software, &spec, (640, 360)).unwrap();
    for i in 0..30 {
        let picture = Arc::new(pool.take().unwrap());
        encoder.send(picture, i * 166_667).unwrap();
    }
    encoder.finish().unwrap();
    assert_eq!(probe_dims(&rig.path).unwrap(), (640, 360));
    assert_eq!(probe_frame_count(&rig.path).unwrap(), 30);
}

#[test]
fn a_long_take_reuses_its_pictures_and_loses_none() {
    let Some(rig) = Rig::new("reuse") else {
        return;
    };
    let spec = rig.cap.enc.clone();
    let pool = Pool::new(&rig.cap.gfx.device, (640, 360));
    let first = Arc::new(pool.take().unwrap());
    let mut encoder = Encoder::open(&spec, (640, 360), &first, &SendWatch::default()).unwrap();
    drop(first);
    for i in 1..600 {
        let picture = Arc::new(pool.take().unwrap());
        encoder.send(picture, i * 166_667).unwrap();
    }
    let made = pool.made();
    encoder.finish().unwrap();
    assert!(made <= 40, "{made} pictures were made for 600 frames");
    assert_eq!(probe_frame_count(&rig.path).unwrap(), 600);
}

#[test]
fn an_unfinished_recording_can_be_read_and_put_on_the_disk() {
    let Some(rig) = Rig::new("unfinished") else {
        return;
    };
    let spec = rig.cap.enc.clone();
    let pool = Pool::new(&rig.cap.gfx.device, (640, 360));
    let first = Arc::new(pool.take().unwrap());
    let mut encoder = Encoder::open(&spec, (640, 360), &first, &SendWatch::default()).unwrap();
    drop(first);
    for i in 1..400 {
        let picture = Arc::new(pool.take().unwrap());
        encoder.send(picture, i * 166_667).unwrap();
    }
    let growing = std::fs::OpenOptions::new().write(true).open(&rig.path);
    growing.unwrap().sync_all().unwrap();
    let copy = rig.path.with_extension("copy.mp4");
    std::fs::copy(&rig.path, &copy).unwrap();
    encoder.finish().unwrap();
    let kept = probe_frame_count(&copy).unwrap();
    assert!(kept >= 340, "{kept} of 400 pictures could be read");
    assert_eq!(probe_frame_count(&rig.path).unwrap(), 400);
}

#[test]
fn an_encoder_that_is_only_dropped_still_finishes_its_file_first() {
    let written = Arc::new(AtomicBool::new(false));
    let its = written.clone();
    let mut encoder = with_worker(move |asked, desk| {
        let _ = asked.recv();
        desk.tell(|p| p.taken = 1);
        let _ = asked.recv();
        std::thread::sleep(Duration::from_millis(300));
        its.store(true, Ordering::SeqCst);
        desk.tell(|p| p.ended = Some("done".into()));
    });
    encoder.send(picture(), 0).unwrap();
    drop(encoder);
    assert!(written.load(Ordering::SeqCst));
}

// Takes every encoder the card has, so it would starve the tests that run beside it.
#[test]
#[ignore]
fn twenty_recordings_at_once_all_work() {
    let runs: Vec<_> = (0..20)
        .map(|i| {
            std::thread::spawn(move || {
                let mut rig = Rig::new(&format!("many-{i}")).unwrap();
                let shown = rig.show(0, (640, 360), RED).map_err(|e| e.to_string());
                std::thread::sleep(Duration::from_secs(3));
                rig.at_ms(3000);
                (shown, rig.recorder().stop().error)
            })
        })
        .collect();
    let done: Vec<_> = runs.into_iter().map(|r| r.join().unwrap()).collect();
    let bad: Vec<_> = done.iter().filter(|d| **d != (Ok(()), None)).collect();
    assert!(bad.is_empty(), "{} of 20 failed: {bad:?}", bad.len());
}
