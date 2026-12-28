use super::*;
use crate::edit::model::{Cut, Speed, Trim};
use crate::edit::sound::{Music, MUSIC};
use crate::export::remap::TimeMap;

fn sound(kind: &str, start_ms: u32, end_ms: u32) -> SoundItem {
    let mut s = SoundItem::new("snd0".into(), kind.into(), start_ms, end_ms);
    if kind == MUSIC {
        s.music = Some(Box::new(Music {
            style: "warm".into(),
            ..Music::default()
        }));
    }
    s
}

fn clock(cuts: &[(u32, u32)], fast: &[(u32, u32)]) -> FilmClock {
    let cuts: Vec<Cut> = cuts
        .iter()
        .map(|(a, b)| Cut {
            id: "c0".into(),
            start_ms: *a,
            end_ms: *b,
        })
        .collect();
    let speed: Vec<Speed> = fast
        .iter()
        .map(|(a, b)| Speed {
            id: "s0".into(),
            start_ms: *a,
            end_ms: *b,
            factor: 4.0,
        })
        .collect();
    let map = TimeMap::build(&Trim::default(), &cuts, &speed, &[], 20_000);
    FilmClock::of(&map, 60)
}

fn hit_of(p: &Placed) -> f64 {
    p.at + p.secs * effect(&p.item.kind).unwrap().hit as f64
}

#[test]
fn a_whoosh_stays_on_its_movement_when_the_clip_is_played_faster() {
    let s = [sound("whoosh", 6000, 7000)];
    let moment = 6000 + 520;
    let slow = placed(&s, &clock(&[], &[]));
    let fast = placed(&s, &clock(&[(0, 1000)], &[(4000, 8000)]));
    assert!((hit_of(&slow[0]) - moment as f64 / 1000.0).abs() < 0.02);
    assert!((hit_of(&fast[0]) - (3.0 + 2.52 / 4.0)).abs() < 0.02);
    assert_eq!((slow[0].secs, fast[0].secs), (1.0, 1.0));
}

#[test]
fn what_belongs_to_a_part_that_was_cut_out_is_silent() {
    let s = [sound("click", 5000, 5200)];
    assert!(placed(&s, &clock(&[(4000, 6000)], &[])).is_empty());
}

#[test]
fn typing_is_as_long_as_it_is_seen() {
    let s = [sound("typing", 4000, 8000)];
    let p = placed(&s, &clock(&[], &[(4000, 8000)]));
    assert!((p[0].at - 4.0).abs() < 0.02 && (p[0].secs - 1.0).abs() < 0.02);
}

#[test]
fn music_for_the_whole_film_is_as_long_as_the_film() {
    let mut s = sound(MUSIC, 0, 1000);
    s.whole = true;
    let p = [s];
    let c = clock(&[(0, 5000)], &[]);
    let all = placed(&p, &c);
    assert!(all[0].at == 0.0 && (all[0].secs - 15.0).abs() < 0.02);
}

#[test]
fn a_sound_that_is_muted_is_not_there() {
    let mut s = sound("ping", 1000, 2000);
    s.muted = true;
    assert!(placed(&[s], &clock(&[], &[])).is_empty());
}
