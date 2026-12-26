use super::*;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
struct HandClock(AtomicU64);

impl Clock for HandClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct Take {
    clock: Arc<HandClock>,
    time: TrackClock,
    path: PathBuf,
    track: Track,
}

fn take(name: &str) -> Take {
    let clock = Arc::new(HandClock::default());
    let time = TrackClock {
        clock: clock.clone(),
        totals: Arc::new(PauseTotals::new()),
        started: Arc::new(AtomicU64::new(0)),
    };
    let path = std::env::temp_dir().join(format!("tcursor-track-{name}.wav"));
    let track = Track::create(path.to_str().unwrap(), 1000, 2, time.clone()).unwrap();
    Take {
        clock,
        time,
        path,
        track,
    }
}

impl Take {
    fn hear(&mut self, now_ms: u64, level: i16, ms: usize) {
        self.clock.0.store(now_ms, Ordering::SeqCst);
        self.track.write(0, &vec![level; ms * 2]).unwrap();
    }

    fn left(self) -> Vec<i16> {
        self.track.finalize().unwrap();
        let wav = hound::WavReader::open(&self.path).unwrap();
        let all: Vec<i16> = wav.into_samples().map(Result::unwrap).collect();
        all.chunks(2).map(|f| f[0]).collect()
    }
}

#[test]
fn sound_after_a_quiet_stretch_stays_where_it_was_heard() {
    let mut t = take("quiet");
    t.hear(100, 7, 10);
    t.hear(110, 7, 10);
    t.hear(900, 9, 10);
    let started = t.time.started.load(Ordering::SeqCst);
    let left = t.left();
    assert_eq!(started, 100);
    assert_eq!(left.iter().position(|&s| s == 9), Some(800));
    assert!(left[20..800].iter().all(|&s| s == 0));
}

#[test]
fn a_block_that_arrives_a_little_late_adds_nothing() {
    let mut t = take("jitter");
    for (now, level) in [(100, 1), (118, 2), (127, 3), (131, 4)] {
        t.hear(now, level, 10);
    }
    assert_eq!(t.left().len(), 40);
}

#[test]
fn a_pause_is_not_filled_with_silence() {
    let mut t = take("pause");
    t.hear(100, 7, 10);
    t.time.totals.pause(110);
    t.time.totals.resume(5110);
    t.hear(5110, 9, 10);
    let left = t.left();
    assert_eq!(left.len(), 20);
    assert_eq!(left.iter().position(|&s| s == 9), Some(10));
}

#[test]
fn a_track_that_first_hears_something_after_a_pause_starts_on_the_recording_clock() {
    let mut t = take("late-start");
    t.time.totals.pause(1000);
    t.time.totals.resume(4000);
    t.hear(4500, 7, 10);
    assert_eq!(t.time.started.load(Ordering::SeqCst), 1500);
}

#[test]
fn a_long_silence_is_written_while_it_happens() {
    let mut t = take("keep-up");
    t.hear(100, 7, 10);
    for now in (150..=6000).step_by(50) {
        t.clock.0.store(now, Ordering::SeqCst);
        t.track.keep_up().unwrap();
    }
    let behind = 6000 - 100 - t.track.written;
    assert!(behind <= QUIET_MS + 50, "{behind} ms behind");
    t.hear(6000, 9, 10);
    assert_eq!(t.left().iter().position(|&s| s == 9), Some(5900));
}

#[test]
fn the_sound_so_far_is_a_whole_file_while_it_is_recorded() {
    let mut t = take("so-far");
    for now in (100..=5000).step_by(50) {
        t.hear(now, 7, 50);
        t.track.keep_up().unwrap();
    }
    let so_far = hound::WavReader::open(&t.path).unwrap().len();
    assert!(so_far >= 2900, "{so_far} of 4900 samples can be read");
}

#[test]
fn nonsense_device_latency_is_ignored() {
    let mut t = take("latency");
    t.clock.0.store(2000, Ordering::SeqCst);
    t.track.write(u64::MAX, &[1; 20]).unwrap();
    assert_eq!(t.time.started.load(Ordering::SeqCst), 2000);
}

#[test]
fn losing_a_device_is_reported_once_and_names_it() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let log = heard.clone();
    let alarm = Alarm::new(
        "microphone",
        Arc::new(move |m: &str| log.lock().unwrap().push(m.to_string())),
    );
    alarm.raise(&"the device was unplugged");
    alarm.raise(&"the device was unplugged");
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), 1);
    assert!(heard[0].contains("microphone") && heard[0].contains("unplugged"));
}
