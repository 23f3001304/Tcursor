use super::sync_tests::{click_wav, clicks, near, seg, take, Take};
use super::*;
use crate::edit::model::{Cut, Trim};
use crate::edit::sound::SoundItem;
use crate::export::remap::TimeMap;
use crate::sound::film::{film_sound, FilmClock, FilmSound};

fn joined(t: &Take, film: Option<&Path>, dur_ms: u64, segs: &[AudioSeg], vol: f32) -> PathBuf {
    let sound = Sound {
        paths: &t.paths,
        format: Format::Mp4,
        mic_shift_ms: 0,
        sys_shift_ms: 0,
        mic_vol: vol,
        sys_vol: 1.0,
        out_dur_ms: dur_ms,
        segs,
        film,
    };
    let (job, left_out) = sound.start().unwrap();
    assert!(left_out.is_empty());
    join(&t.tmp, job, &t.paths, Format::Mp4).unwrap();
    t.paths.folder.join("final.mp4")
}

#[test]
fn a_film_without_a_recorded_sound_still_has_its_own() {
    let t = take("own", "3");
    let film = t.paths.folder.join("film.wav");
    click_wav(&film, 3.0, 1.4);
    let out = joined(&t, Some(&film), 3000, &[], 1.0);
    near(&clicks(&out), &[1.4]);
    let _ = std::fs::remove_dir_all(&t.paths.folder);
}

// The recording is cut, the added sounds lie on the clock of the finished film already.
#[test]
fn a_cut_moves_the_recording_and_not_the_added_sounds() {
    let t = take("both", "2");
    click_wav(&t.paths.mic(), 3.0, 2.5);
    let film = t.paths.folder.join("film.wav");
    click_wav(&film, 2.0, 0.6);
    let segs = [seg(0.0, 1.0, 1.0), seg(2.0, 3.0, 1.0)];
    let out = joined(&t, Some(&film), 2000, &segs, 1.0);
    near(&clicks(&out), &[0.6, 1.5]);
    let _ = std::fs::remove_dir_all(&t.paths.folder);
}

#[test]
fn a_sound_on_a_moment_is_heard_at_that_moment_of_the_finished_film() {
    let t = take("moment", "4");
    let cut = Cut {
        id: "c0".into(),
        start_ms: 500,
        end_ms: 1500,
    };
    let map = TimeMap::build(&Trim::default(), &[cut], &[], &[], 5000);
    let mut s = SoundItem::new("snd0".into(), "click".into(), 3000, 3200);
    s.gain = 2.0;
    let of = FilmSound {
        sounds: &[s],
        clock: &FilmClock::of(&map, 30),
        mic_shift_ms: 0,
        mic_volume: 1.0,
    };
    let film = film_sound(&t.paths, &of).unwrap();
    let out = joined(&t, film.as_deref(), 4000, &[], 1.0);
    near(&clicks(&out), &[2.01]);
    let _ = std::fs::remove_dir_all(&t.paths.folder);
}

// Two sounds that are each nearly full do not break when they meet.
#[test]
fn the_sum_stays_under_full() {
    let t = take("sum", "2");
    let film = t.paths.folder.join("film.wav");
    click_wav(&film, 2.0, 1.0);
    click_wav(&t.paths.mic(), 2.0, 1.0);
    let out = joined(&t, Some(&film), 2000, &[], 1.5);
    let said = crate::process::proc::ffcmd("ffmpeg")
        .args(["-v", "info", "-i"])
        .arg(&out)
        .args(["-af", "volumedetect", "-f", "null", "-"])
        .output()
        .unwrap()
        .stderr;
    let said = String::from_utf8_lossy(&said).into_owned();
    let top = said.split("max_volume: ").nth(1).unwrap();
    let top: f32 = top.split(' ').next().unwrap().parse().unwrap();
    assert!((-2.5..-0.3).contains(&top), "{top}");
    let _ = std::fs::remove_dir_all(&t.paths.folder);
}
