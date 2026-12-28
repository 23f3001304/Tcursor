use super::*;
use crate::export::remap::TimeMap;
use crate::sound::dsp::chance::Chance;

// A voice that is made of short tones with gaps, over the noise of a room.
pub fn voice(path: &Path, secs: f32, said: &[(f32, f32)]) {
    let rate = 16_000;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut c = Chance::new(5);
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..(secs * rate as f32) as usize {
        let t = i as f32 / rate as f32;
        let on = said.iter().any(|(a, b)| t >= *a && t < *b) && (t * 5.0).fract() < 0.75;
        let tone = (t * 220.0 * std::f32::consts::TAU).sin() * 0.25;
        let v = c.both() * 0.001 + if on { tone } else { 0.0 };
        w.write_sample((v * 32_000.0) as i16).unwrap();
    }
    w.finalize().unwrap();
}

fn file(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tcursor-speech-{name}-{}.wav", std::process::id()))
}

fn plain(secs: u32) -> FilmClock {
    FilmClock::of(&TimeMap::identity(secs * 1000), 60)
}

#[test]
fn sentences_are_found_and_short_breaths_do_not_split_them() {
    let path = file("found");
    voice(&path, 12.0, &[(1.0, 3.0), (3.8, 5.0), (8.0, 9.5)]);
    let s = Speech::of(&path, 0, 1.0, &plain(12));
    std::fs::remove_file(&path).ok();
    assert_eq!(s.spans.len(), 2, "{:?}", s.spans);
    assert!((s.spans[0].0 - 1.0).abs() < 0.15 && (s.spans[0].1 - 5.0).abs() < 0.2);
    assert!((-26.0..-12.0).contains(&s.loud), "{}", s.loud);
}

#[test]
fn a_quiet_room_and_a_single_knock_are_no_speech() {
    let path = file("quiet");
    voice(&path, 6.0, &[(2.0, 2.04)]);
    let s = Speech::of(&path, 0, 1.0, &plain(6));
    std::fs::remove_file(&path).ok();
    assert!(s.spans.is_empty(), "{:?}", s.spans);
}

#[test]
fn a_microphone_that_is_turned_off_moves_nothing() {
    let path = file("off");
    voice(&path, 4.0, &[(1.0, 3.0)]);
    let s = Speech::of(&path, 0, 0.0, &plain(4));
    std::fs::remove_file(&path).ok();
    assert_eq!(s, Speech::default());
}

#[test]
fn the_music_is_down_before_the_first_word_and_comes_back_without_a_jump() {
    let s = Speech {
        spans: vec![(2.0, 4.0), (6.5, 7.0)],
        loud: -18.0,
    };
    let c = s.curve(10.0);
    let at = |t: f64| c[(t * PER_SEC as f64) as usize];
    assert_eq!(at(1.3), 0.0);
    assert!(at(1.92) > 0.99 && at(3.0) == 1.0 && at(4.2) > 0.99);
    assert!(at(5.5) < 0.01 && at(6.45) > 0.99 && at(9.0) == 0.0);
    let steepest = c
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    assert!(steepest < 0.04, "{steepest}");
}
