use super::*;
use crate::edit::sound::{SoundItem, MUSIC};

fn level(x: &Stereo, from: f32, to: f32) -> f32 {
    let part = (from * SR) as usize..(to * SR) as usize;
    let n = part.len() as f32;
    10.0 * (x.l[part].iter().map(|v| v * v).sum::<f32>() / n).log10()
}

fn tone(secs: f32) -> Stereo {
    let hz = 220.0 / SR;
    let l: Vec<f32> = (0..(secs * SR) as usize)
        .map(|i| (i as f32 * hz * std::f32::consts::TAU).sin() * 0.2)
        .collect();
    Stereo { r: l.clone(), l }
}

fn laid(item: &SoundItem, speech: &Speech) -> Stereo {
    let mut out = Stereo::secs(12.0);
    let p = Placed {
        item,
        at: 0.0,
        secs: 12.0,
    };
    lay(&mut out, &p, &tone(12.0), &Ducking::of(speech, 12.0));
    out
}

fn talk() -> Speech {
    Speech {
        spans: vec![(4.0, 7.0)],
        loud: -19.0,
    }
}

#[test]
fn music_goes_under_the_voice_and_an_effect_only_a_little() {
    let music = laid(
        &SoundItem::new("a".into(), MUSIC.into(), 0, 12_000),
        &talk(),
    );
    let deep = level(&music, 1.0, 3.0) - level(&music, 4.5, 6.5);
    assert!((deep - 12.0).abs() < 0.8, "{deep}");
    let hum = laid(
        &SoundItem::new("b".into(), "hum".into(), 0, 12_000),
        &talk(),
    );
    let deep = level(&hum, 1.0, 3.0) - level(&hum, 4.5, 6.5);
    assert!((3.5..5.0).contains(&deep), "{deep}");
    assert!((level(&music, 9.0, 11.0) - level(&music, 1.0, 3.0)).abs() < 0.2);
}

#[test]
fn without_a_voice_nothing_is_turned_down() {
    let x = laid(
        &SoundItem::new("a".into(), MUSIC.into(), 0, 12_000),
        &Speech::default(),
    );
    assert!((level(&x, 0.5, 11.5) - level(&tone(12.0), 0.5, 11.5)).abs() < 0.05);
}

#[test]
fn a_sound_that_begins_before_the_film_is_heard_from_its_middle() {
    let item = SoundItem::new("a".into(), "whoosh".into(), 0, 1000);
    let mut out = Stereo::secs(1.0);
    let mut x = Stereo::secs(1.0);
    x.l[24_000] = 0.5;
    let p = Placed {
        item: &item,
        at: -0.25,
        secs: 1.0,
    };
    lay(&mut out, &p, &x, &Ducking::of(&Speech::default(), 1.0));
    assert!((out.l[12_000] - 0.5).abs() < 1e-4);
}

#[test]
fn a_fade_starts_from_nothing_and_ends_in_nothing() {
    let mut item = SoundItem::new("a".into(), MUSIC.into(), 0, 12_000);
    (item.fade_in_ms, item.fade_out_ms) = (2000, 3000);
    let x = laid(&item, &Speech::default());
    assert!(level(&x, 0.0, 0.1) < level(&x, 5.0, 6.0) - 30.0);
    assert!((level(&x, 0.9, 1.1) - level(&x, 5.0, 6.0) + 6.0).abs() < 1.0);
    assert!(level(&x, 11.9, 12.0) < level(&x, 5.0, 6.0) - 35.0);
}
