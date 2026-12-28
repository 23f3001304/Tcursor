use super::*;

#[allow(clippy::too_many_arguments)]
pub fn mux(
    tmp: &Path,
    paths: &ProjectPaths,
    format: Format,
    mic_shift_ms: i64,
    sys_shift_ms: i64,
    mic_vol: f32,
    sys_vol: f32,
    out_dur_ms: u64,
    segs: &[AudioSeg],
) -> Result<Vec<String>> {
    let sound = Sound {
        paths,
        format,
        mic_shift_ms,
        sys_shift_ms,
        mic_vol,
        sys_vol,
        out_dur_ms,
        segs,
        film: None,
    };
    let (job, left_out) = sound.start()?;
    join(tmp, job, paths, format)?;
    assert!(!paths.folder.join("tmp_export_sound.mp4").exists());
    Ok(left_out)
}

fn tmp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tcursor-mux-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn no_audio_renames_tmp_to_final_with_the_format_extension() {
    let folder = tmp_dir("mp4");
    let paths = ProjectPaths {
        folder: folder.clone(),
    };
    let tmp = folder.join("tmp_export.mp4");
    std::fs::write(&tmp, b"fake video bytes").unwrap();
    mux(&tmp, &paths, Format::Mp4, 0, 0, 1.0, 1.0, 10_000, &[]).expect("mux");
    assert!(folder.join("final.mp4").exists());
    assert!(!tmp.exists());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn gif_always_takes_the_no_audio_path_even_with_recorded_audio() {
    let folder = tmp_dir("gif");
    let paths = ProjectPaths {
        folder: folder.clone(),
    };
    let tmp = folder.join("tmp_export.gif");
    std::fs::write(&tmp, b"fake gif bytes").unwrap();
    std::fs::write(paths.mic(), b"fake mic wav").unwrap();
    mux(&tmp, &paths, Format::Gif, 0, 0, 1.0, 1.0, 10_000, &[]).expect("mux");
    assert!(folder.join("final.gif").exists());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn webm_final_path_uses_the_webm_extension() {
    let folder = tmp_dir("webm");
    let paths = ProjectPaths {
        folder: folder.clone(),
    };
    let tmp = folder.join("tmp_export.webm");
    std::fs::write(&tmp, b"fake webm bytes").unwrap();
    mux(&tmp, &paths, Format::WebM, 0, 0, 1.0, 1.0, 10_000, &[]).expect("mux");
    assert!(folder.join("final.webm").exists());
    let _ = std::fs::remove_dir_all(&folder);
}

fn track(path: &str, shift_ms: i64, vol: f32) -> AudioTrack<'_> {
    AudioTrack {
        path: Path::new(path),
        shift_ms,
        vol,
    }
}

fn args_of(tracks: &[AudioTrack], segs: &[AudioSeg]) -> Vec<String> {
    sound_args(tracks, "aac", 1500, Path::new("s.mp4"), segs, None)
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn an_unreadable_sound_is_left_out_and_named_instead_of_failing_the_export() {
    let folder = tmp_dir("badwav");
    let paths = ProjectPaths {
        folder: folder.clone(),
    };
    let tmp = folder.join("tmp_export.mp4");
    std::fs::write(&tmp, b"fake video bytes").unwrap();
    std::fs::write(paths.mic(), b"").unwrap();
    let left_out = mux(&tmp, &paths, Format::Mp4, 0, 0, 1.0, 1.0, 1000, &[]).expect("mux");
    assert!(folder.join("final.mp4").exists());
    assert!(
        left_out.len() == 1 && left_out[0].contains("microphone"),
        "{left_out:?}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_sound_is_as_long_as_the_picture_and_the_output_comes_last() {
    for tracks in [
        vec![track("mic.wav", 0, 1.0)],
        vec![track("mic.wav", 0, 1.0), track("sys.wav", 0, 1.0)],
    ] {
        let a = args_of(&tracks, &[]);
        assert_eq!(a[a.len() - 3..], ["-t", "1.500", "s.mp4"], "{a:?}");
    }
}

#[test]
fn without_segments_the_tracks_are_levelled_and_mixed() {
    let two = args_of(&[track("mic.wav", 0, 1.0), track("sys.wav", 0, 0.5)], &[]);
    let mix = "[0:a]volume=1[m];[1:a]volume=0.5[s];[m][s]amix=inputs=2:normalize=0[a]";
    assert_eq!(
        two[..5],
        ["-i", "mic.wav", "-i", "sys.wav", "-filter_complex"]
    );
    assert_eq!(two[5..10], [mix, "-map", "[a]", "-c:a", "aac"]);
    let plain = [AudioSeg {
        start_s: 0.0,
        end_s: 1.5,
        factor: 1.0,
        silent: false,
    }];
    let one = args_of(&[track("mic.wav", -250, 1.0)], &plain);
    assert_eq!(one[..4], ["-ss", "0.250", "-i", "mic.wav"]);
    assert_eq!(one[4..6], ["-filter_complex", "[0:a]volume=1[a]"]);
}

#[test]
fn segments_ride_the_mix_on_x_and_land_on_a_for_both_track_counts() {
    let seg = |start_s, end_s, factor| AudioSeg {
        start_s,
        end_s,
        factor,
        silent: false,
    };
    let segs = [seg(0.0, 1.0, 1.0), seg(2.0, 3.0, 2.0)];
    let filter = |tracks: &[AudioTrack]| {
        let a = args_of(tracks, &segs);
        let i = a.iter().position(|x| x == "-filter_complex").unwrap();
        a[i + 1].clone()
    };
    let two = filter(&[track("mic.wav", 0, 1.0), track("sys.wav", 0, 1.0)]);
    let mix = "[0:a]volume=1[m];[1:a]volume=1[s];[m][s]amix=inputs=2:normalize=0[x];";
    assert!(
        two.starts_with(&format!("{mix}[x]asplit=2[x0][x1];")),
        "{two}"
    );
    let one = filter(&[track("mic.wav", 0, 0.8)]);
    assert!(one.starts_with("[0:a]volume=0.8[x];[x]asplit=2"), "{one}");
    assert!(two.ends_with("concat=n=2:v=0:a=1[a]") && one.ends_with("concat=n=2:v=0:a=1[a]"));
}

#[path = "audio_mux_ffmpeg_tests.rs"]
mod ffmpeg_tests;
