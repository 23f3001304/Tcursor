use super::play::{Group, What};
use super::*;
use crate::sound::dsp::level::limit::true_peak;
use crate::sound::dsp::level::loud::loudness;
use crate::sound::music::style::styles;
use crate::sound::SR;

fn ask(style: &str, secs: f32) -> Ask {
    Ask {
        style: style.into(),
        secs,
        ..Ask::default()
    }
}

#[test]
fn every_style_is_as_loud_as_it_should_be_and_ends_in_silence() {
    for s in styles() {
        let x = make(&ask(s.key, 16.0)).unwrap();
        assert_eq!(x.len(), (16.0 * SR) as usize, "{}", s.key);
        let all = x.l.iter().chain(&x.r);
        assert!(all.clone().all(|v| v.is_finite()), "{}", s.key);
        assert!(
            (loudness(&x) - LOUD).abs() < 0.3,
            "{} is {}",
            s.key,
            loudness(&x)
        );
        assert!(
            true_peak(&x) < 0.89,
            "{} has a peak of {}",
            s.key,
            true_peak(&x)
        );
        let end = x.l[x.len() - 200..]
            .iter()
            .fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(
            end < 0.004 && x.l[0].abs() < 0.004,
            "{} ends at {end}",
            s.key
        );
        let mean = all.sum::<f32>() / (2 * x.len()) as f32;
        assert!(mean.abs() < 0.002, "{} leans to {mean}", s.key);
    }
}

#[test]
fn the_same_wish_is_the_same_music_and_another_take_is_not() {
    let a = ask("curious", 9.0);
    assert_eq!(make(&a), make(&a));
    let b = Ask {
        take: 1,
        ..a.clone()
    };
    assert_ne!(write(&a).unwrap().events, write(&b).unwrap().events);
}

#[test]
fn a_style_that_nobody_knows_makes_nothing() {
    assert!(make(&ask("polka", 9.0)).is_none());
}

#[test]
fn a_wish_for_pace_and_key_is_followed() {
    let a = Ask {
        bpm: Some(100.0),
        key: Key::read("E"),
        ..ask("bright", 40.0)
    };
    let s = write(&a).unwrap();
    assert!((s.bpm - 100.0).abs() <= 3.1, "{}", s.bpm);
    assert_eq!(s.score.key.name(), "E major");
    // House is a style in minor, so it takes the key with the same notes.
    let a = Ask {
        style: "house".into(),
        ..a
    };
    assert_eq!(write(&a).unwrap().score.key.name(), "C# minor");
}

// The ear forgives a passing note, not a held one that the chord does not know.
#[test]
fn what_is_held_belongs_to_the_chord() {
    for s in styles() {
        let sheet = write(&ask(s.key, 48.0)).unwrap();
        let root = sheet.score.key.root;
        let (mut long, mut strange) = (0, 0);
        for e in &sheet.events {
            let What::Note { note, secs, .. } = e.what else {
                continue;
            };
            let bar = sheet.way.bars.iter().position(|b| e.at < b.end() - 0.02);
            let Some(bar) = bar.filter(|_| secs > 0.9) else {
                continue;
            };
            let c = &sheet.score.chords[bar];
            long += 1;
            strange += !(c.has(note - root) || (note - root - c.bass) % 12 == 0) as usize;
        }
        assert!(strange * 20 <= long, "{}: {strange} of {long}", s.key);
    }
}

#[test]
fn a_hit_is_struck_exactly_when_it_was_asked_for() {
    for s in styles() {
        let a = Ask {
            hits: vec![7.3, 13.9],
            ..ask(s.key, 21.0)
        };
        let sheet = write(&a).unwrap();
        for hit in &a.hits {
            let near = sheet.events.iter().filter(|e| (e.at - hit).abs() < 0.012);
            assert!(near.count() >= 2, "{} misses {hit}", s.key);
        }
    }
}

// Below 50 Hz and above the middle the bass has no business.
#[test]
fn the_bass_stays_low_and_alone() {
    for s in styles() {
        let sheet = write(&ask(s.key, 40.0)).unwrap();
        let notes = |g: Group| {
            sheet
                .events
                .iter()
                .filter(move |e| e.group == g)
                .filter_map(|e| match e.what {
                    What::Note { note, .. } => Some(note),
                    _ => None,
                })
        };
        assert!(
            notes(Group::Bass).all(|n| (24..=60).contains(&n)),
            "{}",
            s.key
        );
        assert!(notes(Group::Keys).all(|n| n >= 40), "{}", s.key);
    }
}
