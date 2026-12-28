use super::chord::{row, Chord};
use super::voicing::Choir;
use super::{Key, MAJOR, MINOR};
use crate::sound::music::style::{styles, Role};

#[test]
fn keys_are_read_as_people_write_them() {
    let read = |t: &str| Key::read(t).map(|k| (k.root, k.minor));
    assert_eq!(read("D"), Some((2, false)));
    assert_eq!(read("F# minor"), Some((6, true)));
    assert_eq!(read("Bbm"), Some((10, true)));
    assert_eq!(read("Cb"), Some((11, false)));
    assert_eq!((read("H"), read("D dur"), read("")), (None, None, None));
}

#[test]
fn a_chord_is_what_its_name_says() {
    let c = Chord::read("4maj7/1").unwrap();
    assert_eq!((c.root, c.bass), (5, 0));
    assert!([5, 9, 0, 4].iter().all(|n| c.has(*n)) && !c.has(7));
    assert!(Chord::read("4maj8").is_none() && Chord::read("9").is_none());
}

// Every chord of every style can be read, and lies in the key or at most two notes outside of it.
#[test]
fn the_chords_of_the_styles_belong_together() {
    for s in styles() {
        let steps = if s.minor { MINOR } else { MAJOR };
        for line in s.main.iter().chain(s.other).chain([&s.close]) {
            let all = row(line);
            assert_eq!(all.len(), line.split_whitespace().count(), "{line}");
            for c in &all {
                let out = (0..12).filter(|n| c.has(*n) && !steps.contains(n)).count();
                assert!(out <= 2, "{}: {c:?} in {line}", s.key);
            }
        }
        let last = row(s.close).pop().unwrap();
        assert_eq!(last.bass, 0, "{} does not come home", s.key);
    }
}

// Voices lead into each other: none leaps when the chord changes.
#[test]
fn voices_go_short_ways() {
    for s in styles() {
        for l in s
            .layers
            .iter()
            .filter(|l| !matches!(l.role, Role::Low | Role::Tune(_)))
        {
            for line in s.main {
                let mut twice = row(line);
                twice.extend(row(line));
                let all = l.choir.through(&twice, 2);
                let mut far = 0;
                for w in all.windows(2).filter(|w| w[0].len() == w[1].len()) {
                    far += w[0]
                        .iter()
                        .zip(&w[1])
                        .map(|(a, b)| (a - b).abs())
                        .sum::<i32>();
                }
                let each = far as f32 / ((all.len() - 1) * l.choir.voices) as f32;
                assert!(each < 3.2, "{}: {each} half tones a voice in {line}", s.key);
                let inside = |n: &i32| *n >= l.choir.low && *n <= l.choir.high;
                assert!(all.iter().flatten().all(inside));
            }
        }
    }
}

#[test]
fn a_choir_does_not_put_close_notes_down_low() {
    let choir = Choir {
        voices: 4,
        low: 40,
        high: 76,
    };
    for v in choir.through(&row("1maj7 4maj9 2m7 5"), 0) {
        for w in v.windows(2).filter(|w| w[0] < 48) {
            assert!(w[1] - w[0] >= 4, "{v:?}");
        }
    }
}
