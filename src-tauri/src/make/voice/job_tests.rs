use super::*;
use crate::make::fake::Place;
use crate::make::voice::speak;
use crate::ports::secrets::fake::FakeSecrets;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn of(say: &str) -> Say {
    Say {
        say: say.into(),
        ..Say::default()
    }
}

fn said(place: &Place, of: Say) -> Result<Speech, String> {
    speak(
        &place.0,
        &FakeSecrets::default(),
        None,
        of,
        &Watch::default(),
    )
}

fn files(place: &Place) -> usize {
    std::fs::read_dir(place.0.voices()).map_or(0, |d| d.count())
}

#[test]
fn a_text_becomes_one_file_and_every_word_has_its_time() {
    let place = Place::new("voice-one");
    let own = said(&place, of("The camera moves. It is there, on the word.")).unwrap();
    let x = ready::kept(&place.0.voices().join(&own.file)).unwrap();
    assert!(ready::ms(x.len()).abs_diff(own.ms) <= 1);
    let words: Vec<&str> = own.words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(words.join(" "), own.of.say);
    assert!(own.words.windows(2).all(|w| w[0].end_ms <= w[1].start_ms));
    assert!(own.words.last().unwrap().end_ms <= own.ms);
    // A breath between the sentences.
    let gap = own.words[3].start_ms - own.words[2].end_ms;
    assert!((300..600).contains(&gap), "{gap}");
    // The sound is really there when a word begins, and not before it.
    let at = |ms: u32| {
        let i = ready::samples(ms);
        x[i..i + 480].iter().fold(0.0f32, |a, v| a.max(v.abs()))
    };
    let it = own.words[3].start_ms;
    assert!(at(it + 20) > 0.05 && at(it - 60) < 0.005);
}

#[test]
fn one_changed_sentence_is_the_only_new_one() {
    let place = Place::new("voice-again");
    let first = said(&place, of("One is here. Two is here.")).unwrap();
    let now = files(&place);
    assert_eq!(
        said(&place, of("One  is here. Two is here.")).unwrap(),
        first
    );
    assert_eq!(files(&place), now, "the same is not said twice");
    let next = said(&place, of("One is here. Three is here.")).unwrap();
    // A sentence with its times, and the new whole.
    assert_eq!(files(&place), now + 3);
    assert_eq!(first.words[..3], next.words[..3]);
}

#[test]
fn pace_and_voice_make_it_another_one() {
    let place = Place::new("voice-pace");
    let own = said(&place, of("One two three four.")).unwrap();
    assert_eq!(own.of.voice, "Ada");
    let quick = Say {
        pace: 1.5,
        ..of("One two three four.")
    };
    let quick = said(&place, quick).unwrap();
    assert!(quick.ms * 14 < own.ms * 10, "{} {}", quick.ms, own.ms);
    let loud = Say {
        how: "excited".into(),
        ..of("One two three four.")
    };
    // This voice does not understand it, so nothing new is said.
    let now = files(&place);
    said(&place, loud).unwrap();
    assert_eq!(files(&place), now);
}

#[test]
fn what_makes_no_sense_is_turned_down() {
    let place = Place::new("voice-no");
    assert!(said(&place, of(" ... ")).is_err());
    assert!(said(&place, of(&"word ".repeat(700)))
        .unwrap_err()
        .contains("too long"));
    let e = said(
        &place,
        Say {
            voice: "Nobody".into(),
            ..of("Hello.")
        },
    );
    assert!(e.unwrap_err().contains("Ada"));
    assert_eq!(files(&place), 0);
}

// A voice that does not say when it says what, as most of them.
struct Mute(Arc<AtomicUsize>);

impl Speaker for Mute {
    fn name(&self) -> &'static str {
        "Mute"
    }
    fn voices(&self) -> Result<Vec<Voice>, String> {
        Ok(vec![Voice::default()])
    }
    fn say(&self, o: &Order, _: &Watch, each: speaker::Each) -> Result<(), String> {
        self.0.fetch_add(o.lines.len(), Ordering::Relaxed);
        use crate::ports::voice::fake::{hum, wav};
        let mut all = o.lines.iter().enumerate();
        all.try_for_each(|(i, l)| {
            let wav = wav(&hum(l, 24_000, 1.0).0, 24_000);
            let marks = Vec::new();
            each(i, Spoken { wav, marks })
        })
    }
}

// Hears the second word of each sentence 90 ms after it really begins, and the others not at all.
struct Half;

impl Ear for Half {
    fn hear(&self, wav: &Path, _: &str, _: &Watch) -> Result<Vec<CaptionWord>, String> {
        let x = ready::kept(wav)?;
        let begins = Levels::of(&x).stretches(500);
        let word = |(from, _): &(u32, u32)| CaptionWord {
            start_ms: from + 390,
            end_ms: from + 500,
            text: "two".into(),
        };
        Ok(begins.iter().map(word).collect())
    }
}

#[test]
fn speech_recognition_makes_guessed_times_better() {
    let place = Place::new("voice-ear");
    let count = Arc::new(AtomicUsize::new(0));
    let room = crate::make::job::Room::new().unwrap();
    let w = Watch::default();
    let job = |ear| Job {
        speaker: Box::new(Mute(count.clone())),
        voice: Voice::default(),
        of: of("Maybe two go. Maybe two stay."),
        kept: Kept(place.0.voices()),
        ear,
        w: &w,
        room: room.path(),
    };
    let first = job(None).run().unwrap();
    assert_eq!(count.load(Ordering::Relaxed), 2);
    let better = job(Some(&Half as &dyn Ear)).run().unwrap();
    assert_eq!(count.load(Ordering::Relaxed), 2, "it only listens");
    assert_eq!(better.file, first.file);
    let begins = |s: &Speech, i: usize| s.words[i + 1].start_ms - s.words[i].start_ms;
    assert_eq!((begins(&better, 0), begins(&better, 3)), (390, 390));
    assert_ne!(begins(&first, 0), 390);
}
