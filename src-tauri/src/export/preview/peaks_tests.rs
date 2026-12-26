use super::*;
use crate::events::model::{EventLog, ScreenInfo};
use crate::session::sync::SyncLog;

const RATE: u32 = 48_000;

fn tone(t: f64) -> f32 {
    (t * 300.0 * std::f64::consts::TAU).sin() as f32
}

fn spec(rate: u32, channels: u16, float: bool) -> hound::WavSpec {
    hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: if float { 32 } else { 16 },
        sample_format: if float {
            hound::SampleFormat::Float
        } else {
            hound::SampleFormat::Int
        },
    }
}

fn write(path: &Path, s: hound::WavSpec, ms: u32, level: impl Fn(f64) -> f32) {
    let mut w = hound::WavWriter::create(path, s).unwrap();
    for i in 0..(s.sample_rate as u64 * ms as u64 / 1000) {
        let t = i as f64 / s.sample_rate as f64;
        let v = tone(t) * level(t);
        for ch in 0..s.channels {
            let v = if ch + 1 == s.channels { v } else { 0.0 };
            match s.sample_format {
                hound::SampleFormat::Float => w.write_sample(v).unwrap(),
                hound::SampleFormat::Int => w.write_sample((v * 32_767.0) as i16).unwrap(),
            }
        }
    }
    w.finalize().unwrap();
}

fn project(name: &str, video_start: u64, mic_ms: u64) -> ProjectPaths {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_peaks_{name}")),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let screen = ScreenInfo {
        w: 1920,
        h: 1080,
        origin_x: 0,
        origin_y: 0,
    };
    EventLog {
        started_unix_ms: 0,
        screen,
        events: vec![],
    }
    .save(&paths.events())
    .unwrap();
    SyncLog {
        frames: (0..=80).map(|k| video_start + k * 50).collect(),
        mic_ms: Some(mic_ms),
        system_ms: Some(mic_ms),
        ..Default::default()
    }
    .save(&paths.sync())
    .unwrap();
    paths
}

fn ask(paths: &ProjectPaths, which: &str) -> Vec<u8> {
    let got =
        audio_peaks_blocking(paths.folder.to_string_lossy().into_owned(), which.into()).unwrap();
    assert_eq!(got.per_sec, 50);
    got.peaks
}

fn speech(t: f64) -> f32 {
    if (1.0..2.0).contains(&t) {
        0.1
    } else {
        0.0005
    }
}

#[test]
fn one_peak_every_20_ms_for_any_format_rate_and_channel_count() {
    let path = std::env::temp_dir().join("tcursor_peaks_formats.wav");
    for (rate, channels, float) in [
        (48_000, 1, false),
        (44_100, 2, false),
        (11_025, 1, false),
        (16_000, 6, true),
    ] {
        write(&path, spec(rate, channels, float), 3000, speech);
        let got = slice_peaks(&path).unwrap();
        assert_eq!(got.len(), 150, "{rate} Hz, {channels} channels");
        assert!(got[..50].iter().all(|v| *v < 0.001));
        assert!(got[51..99].iter().all(|v| (0.09..0.101).contains(v)));
        assert!(got[101..].iter().all(|v| *v < 0.001));
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_last_slice_that_is_not_full_still_counts() {
    let s = Slicer::new(1000, 1);
    assert_eq!(s.run([0.1; 20].into_iter()), vec![0.1]);
    assert_eq!(s.run([0.1; 21].into_iter()), vec![0.1, 0.1]);
    assert_eq!(s.run([0.1; 5].into_iter()), vec![0.1]);
    assert!(s.run(std::iter::empty()).is_empty());
}

#[test]
fn speech_is_clearly_visible_and_silence_stays_flat() {
    let mut slices = vec![0.004f32; 100];
    slices.extend([0.02, 0.05, 0.1, 0.06].repeat(25));
    let got = levels(&slices);
    assert!(
        got[..100].iter().all(|v| *v == 0),
        "room noise draws nothing"
    );
    assert!(got[100..].iter().all(|v| *v >= 60), "{:?}", &got[100..104]);
    assert!(got[100..].iter().any(|v| *v == 255));
}

#[test]
fn a_loud_click_does_not_flatten_the_speech() {
    let mut slices = [0.0f32, 0.03, 0.05, 0.08].repeat(50);
    let calm = levels(&slices);
    slices[7] = 1.0;
    let clicked = levels(&slices);
    assert_eq!(clicked[7], 255);
    for i in (0..200).filter(|i| *i != 7) {
        assert!(calm[i].abs_diff(clicked[i]) <= 2, "slice {i}");
    }
}

#[test]
fn a_quiet_microphone_is_still_visible_but_bare_noise_is_not_blown_up() {
    let quiet = levels(&[0.0005f32, 0.01, 0.0005, 0.008].repeat(50));
    assert!(quiet[1] > 100 && quiet[0] == 0, "{:?}", &quiet[..4]);
    let noise = levels(&[0.0030f32, 0.0035, 0.0040, 0.0045].repeat(50));
    assert!(noise.iter().all(|v| *v == 0));
    assert_eq!(levels(&[0.0; 5]), vec![0; 5]);
    assert!(levels(&[]).is_empty());
}

#[test]
fn steady_music_without_a_pause_keeps_its_shape() {
    let got = levels(&[0.4f32, 0.5, 0.8, 0.6].repeat(50));
    assert!(got[0] > 120 && got[0] < got[1] && got[1] < got[3] && got[3] < got[2]);
}

#[test]
fn index_0_is_the_first_video_frame_whichever_started_first() {
    let p = vec![1, 2, 3, 4, 5];
    assert_eq!(on_clip_clock(p.clone(), 0, 0), p);
    assert_eq!(on_clip_clock(p.clone(), 40, 1000), [0, 0, 1, 2, 3, 4, 5]);
    assert_eq!(on_clip_clock(p.clone(), -45, 1000), [3, 4, 5]);
    assert_eq!(on_clip_clock(p.clone(), 40, 70), [0, 0, 1, 2]);
    assert!(on_clip_clock(p.clone(), -5000, 1000).is_empty());
    assert_eq!(on_clip_clock(p, i64::MAX / 2, 60), [0, 0, 0]);
    assert!(on_clip_clock(vec![], 5000, 1000).is_empty());
}

#[test]
fn the_command_lines_a_track_up_with_the_picture_and_follows_the_audio_offset() {
    let paths = project("aligned", 800, 300);
    write(&paths.mic(), spec(RATE, 1, false), 5000, speech);
    let first_loud = |p: &[u8]| p.iter().position(|v| *v > 100).unwrap();
    let got = ask(&paths, "mic");
    assert_eq!(
        first_loud(&got),
        25,
        "1000 ms into a mic that led by 500 ms"
    );
    assert_eq!(
        got.len(),
        200,
        "the 4 s clip, not the 4.5 s left of the track"
    );

    let mut doc = crate::edit::seed::load_or_seed(&paths);
    doc.settings.audio_offset_ms = 200;
    doc.save(&paths.edit()).unwrap();
    assert_eq!(first_loud(&ask(&paths, "mic")), 35);
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn peaks_are_read_once_and_kept_beside_the_project() {
    let paths = project("cached", 0, 0);
    write(&paths.system(), spec(RATE, 2, false), 2000, speech);
    let first = ask(&paths, "system");
    let kept = paths.folder.join("peaks1_system.bin");
    assert_eq!(std::fs::read(&kept).unwrap(), first);
    write(&paths.system(), spec(RATE, 2, false), 500, |_| 0.0);
    assert_eq!(ask(&paths, "system"), first);
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn a_missing_or_empty_track_has_no_peaks_and_an_unknown_one_is_an_error() {
    let paths = project("absent", 0, 0);
    assert!(ask(&paths, "mic").is_empty());
    write(&paths.mic(), spec(RATE, 1, false), 0, |_| 0.0);
    assert!(ask(&paths, "mic").is_empty());
    let folder = paths.folder.to_string_lossy().into_owned();
    assert!(audio_peaks_blocking(folder, "webcam".into()).is_err());
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
#[ignore = "timing on an hour of audio; run by name"]
fn an_hour_of_audio_is_read_in_seconds() {
    let path = std::env::temp_dir().join("tcursor_peaks_hour.wav");
    write(&path, spec(RATE, 1, false), 3_600_000, speech);
    let t = std::time::Instant::now();
    let got = slice_peaks(&path).unwrap();
    println!("{} slices in {:?}", got.len(), t.elapsed());
    let _ = std::fs::remove_file(&path);
}
