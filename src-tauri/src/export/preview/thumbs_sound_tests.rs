use super::*;
use crate::edit::seed::load_or_seed;
use crate::events::model::{EventLog, ScreenInfo};
use crate::session::sync::SyncLog;
use crate::settings::model::Settings;
use std::path::Path;

const RATE: u32 = 48_000;

fn tone(path: &Path, from_ms: u32, level: f32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..RATE * 3 {
        let ms = i * 1000 / RATE;
        let on = (from_ms..from_ms + 200).contains(&ms);
        let v = (i as f32 * 1000.0 * std::f32::consts::TAU / RATE as f32).sin();
        let v = (if on { v * level } else { 0.0 } * 32_000.0) as i16;
        (w.write_sample(v).unwrap(), w.write_sample(v).unwrap());
    }
    w.finalize().unwrap();
}

fn project(name: &str, mic_ms: Option<u64>, system_ms: Option<u64>) -> ProjectPaths {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_sound_{name}_{}", std::process::id())),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let screen = ScreenInfo {
        w: 320,
        h: 180,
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
        frames: vec![1000, 4000],
        mic_ms,
        system_ms,
        ..Default::default()
    }
    .save(&paths.sync())
    .unwrap();
    if mic_ms.is_some() {
        tone(&paths.mic(), 1000, 0.8);
    }
    if system_ms.is_some() {
        tone(&paths.system(), 2000, 0.4);
    }
    paths
}

fn set(paths: &ProjectPaths, change: impl FnOnce(&mut Settings)) {
    let mut doc = load_or_seed(paths);
    change(&mut doc.settings);
    doc.save(&paths.edit()).unwrap();
}

fn ask(paths: &ProjectPaths) -> Option<PathBuf> {
    if ffcmd_bg("ffmpeg").arg("-version").output().is_err() {
        eprintln!("SKIPPED: no ffmpeg on PATH");
        return None;
    }
    let got = ensure_preview_audio_blocking(paths.folder.to_string_lossy().into_owned());
    Some(PathBuf::from(got.unwrap()))
}

fn heard(file: &Path) -> Vec<(u32, u32)> {
    let pcm = crate::asr::audio::decode_16k_mono(file).unwrap();
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (i, slice) in pcm.chunks(160).enumerate() {
        let (at, top) = (
            i as u32 * 10,
            slice.iter().fold(0.0f32, |m, v| m.max(v.abs())),
        );
        if top < 0.05 {
            continue;
        }
        match out.last_mut() {
            Some((from, len)) if at - (*from + *len) <= 60 => *len = at - *from,
            _ => out.push((at, 0)),
        }
    }
    out
}

fn starts(file: &Path) -> Vec<u32> {
    heard(file)
        .iter()
        .map(|(at, _)| (at + 25) / 50 * 50)
        .collect()
}

fn loudest(file: &Path) -> f32 {
    let pcm = crate::asr::audio::decode_16k_mono(file).unwrap();
    pcm.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

#[test]
fn the_preview_plays_the_microphone_offset_and_volumes_that_are_set_now() {
    let paths = project("settings", Some(1000), Some(1000));
    let Some(first) = ask(&paths) else {
        return;
    };
    assert_eq!(starts(&first), vec![1000, 2000]);
    set(&paths, |s| s.audio_offset_ms = 300);
    let moved = ask(&paths).unwrap();
    assert_eq!(starts(&moved), vec![1300, 2000]);
    set(&paths, |s| s.audio_mic_volume = 0.0);
    let muted = ask(&paths).unwrap();
    assert_eq!(starts(&muted), vec![2000]);
    let full = loudest(&muted);
    set(&paths, |s| s.audio_sys_volume = 0.25);
    let quarter = loudest(&ask(&paths).unwrap()) / full;
    assert!((quarter - 0.25).abs() < 0.03, "{quarter}");
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn the_same_settings_reuse_the_file_and_only_the_current_one_is_kept() {
    let paths = project("kept", Some(1000), None);
    std::fs::write(paths.folder.join("preview_synced.m4a"), b"old").unwrap();
    let Some(first) = ask(&paths) else {
        return;
    };
    let made = std::fs::metadata(&first).unwrap().modified().unwrap();
    assert_eq!(ask(&paths).unwrap(), first);
    assert_eq!(std::fs::metadata(&first).unwrap().modified().unwrap(), made);
    set(&paths, |s| s.audio_mic_volume = 0.5);
    let second = ask(&paths).unwrap();
    assert_ne!(first, second);
    let left: Vec<String> = std::fs::read_dir(&paths.folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("preview_synced"))
        .collect();
    assert_eq!(left, vec![second.file_name().unwrap().to_string_lossy()]);
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn a_track_that_started_after_the_picture_stays_late_in_the_mix() {
    let paths = project("late", Some(1500), Some(1700));
    let Some(file) = ask(&paths) else {
        return;
    };
    assert_eq!(starts(&file), vec![1500, 2700]);
    let _ = std::fs::remove_dir_all(&paths.folder);
}
