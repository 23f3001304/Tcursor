use super::*;
use crate::edit::sound::MUSIC;
use crate::export::remap::TimeMap;

fn project(name: &str) -> ProjectPaths {
    let folder = std::env::temp_dir().join(format!("tcursor-keep-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    ProjectPaths { folder }
}

fn files(p: &ProjectPaths, start: &str) -> usize {
    let all = std::fs::read_dir(&p.folder).unwrap().flatten();
    all.filter(|f| f.file_name().to_string_lossy().starts_with(start))
        .count()
}

fn song(style: &str) -> SoundItem {
    let mut s = SoundItem::new("snd0".into(), MUSIC.into(), 0, 6000);
    s.whole = true;
    s.music = Some(Box::new(Music {
        style: style.into(),
        hits: vec![3000],
        ..Music::default()
    }));
    s
}

fn make(p: &ProjectPaths, sounds: &[SoundItem], secs: u32) -> Option<PathBuf> {
    let clock = FilmClock::of(&TimeMap::identity(secs * 1000), 60);
    let of = FilmSound {
        sounds,
        clock: &clock,
        mic_shift_ms: 0,
        mic_volume: 1.0,
    };
    film_sound(p, &of).unwrap()
}

#[test]
fn the_file_is_as_long_as_the_film_and_is_made_only_once() {
    let p = project("once");
    let sounds = [
        song("curious"),
        SoundItem::new("snd1".into(), "ping".into(), 1000, 2500),
    ];
    let first = make(&p, &sounds, 6).unwrap();
    let x = read(&first).unwrap();
    // As long as the pictures that the export writes: the last one still lasts its sixtieth of a second.
    assert_eq!(x.len(), 361 * RATE as usize / 60);
    assert!(x.peak() > 0.1 && x.peak() < 0.95);
    let made = std::fs::metadata(&first).unwrap().modified().unwrap();
    assert_eq!(make(&p, &sounds, 6).unwrap(), first);
    assert_eq!(std::fs::metadata(&first).unwrap().modified().unwrap(), made);
    let _ = std::fs::remove_dir_all(&p.folder);
}

#[test]
fn a_changed_effect_keeps_the_music_that_is_there() {
    let p = project("again");
    let mut sounds = [
        song("warm"),
        SoundItem::new("snd1".into(), "ping".into(), 1000, 2500),
    ];
    let first = make(&p, &sounds, 6).unwrap();
    sounds[1].gain = 0.5;
    assert_ne!(make(&p, &sounds, 6).unwrap(), first);
    assert_eq!((files(&p, FILM), files(&p, PIECE)), (2, 1));
    let _ = std::fs::remove_dir_all(&p.folder);
}

#[test]
fn old_files_do_not_pile_up() {
    let p = project("old");
    for k in 0..9 {
        let mut s = SoundItem::new("snd0".into(), "ping".into(), 0, 1000);
        s.take = k;
        make(&p, &[s], 2);
    }
    assert_eq!(files(&p, FILM), KEPT + 1);
    let _ = std::fs::remove_dir_all(&p.folder);
}

#[test]
fn a_film_without_sounds_makes_nothing() {
    let p = project("none");
    assert!(make(&p, &[], 6).is_none());
    assert_eq!(files(&p, ""), 0);
    let _ = std::fs::remove_dir_all(&p.folder);
}

#[test]
fn the_moments_of_the_music_follow_a_cut() {
    use crate::edit::model::{Cut, Trim};
    let cut = Cut {
        id: "c0".into(),
        start_ms: 1000,
        end_ms: 2000,
    };
    let map = TimeMap::build(&Trim::default(), &[cut], &[], &[], 10_000);
    let clock = FilmClock::of(&map, 60);
    let s = song("warm");
    let p = Placed {
        item: &s,
        at: 0.0,
        secs: clock.secs(),
    };
    let a = ask(s.music.as_deref().unwrap(), &p, &clock);
    assert!((a.hits[0] - 2.0).abs() < 0.02 && (a.secs - 9.0).abs() < 0.02);
}
