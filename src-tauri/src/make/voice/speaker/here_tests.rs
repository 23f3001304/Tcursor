use super::*;
use crate::edit::speech::{Say, Speech};
use crate::make::fake::Place;
use crate::make::setup::{Change, Voices};
use crate::make::voice::speak;
use crate::ports::secrets::fake::FakeSecrets;

fn place(name: &str) -> Place {
    let place = Place::new(name);
    let change = Change {
        voices: Some(Voices::Here),
        ..Change::default()
    };
    place.0.choose(change).unwrap();
    place
}

fn said(p: &Place, of: Say) -> Result<Speech, String> {
    speak(&p.0, &FakeSecrets::default(), None, of, &Watch::default())
}

fn of(say: &str) -> Say {
    Say {
        say: say.into(),
        ..Say::default()
    }
}

#[test]
fn the_small_voice_reads_numbers_as_words_and_keeps_them_as_written() {
    let p = place("here-small").with(&packs::VOICES);
    let own = said(&p, of("It has 7 parts. All of them move.")).unwrap();
    let words: Vec<&str> = own.words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(words[..4], ["It", "has", "7", "parts."]);
    assert_eq!((own.of.voice.as_str(), own.guessed), ("Hugh", true));
    assert!(own.words.windows(2).all(|w| w[0].end_ms <= w[1].start_ms));
    let e = said(&p, of("FAIL")).unwrap_err();
    assert!(e.contains("the weights are broken"), "{e}");
}

#[test]
fn the_large_voice_gets_the_language_and_how_to_say_it() {
    let p = place("here-large")
        .with(&packs::VOICES)
        .with(&packs::EXPRESSIVE);
    let calm = Say {
        how: "calm".into(),
        language: "de-AT".into(),
        ..of("Hier ist sie. Und da auch.")
    };
    assert_eq!(said(&p, calm.clone()).unwrap().of.voice, "Ryan");
    let strange = Say {
        language: "hi".into(),
        ..calm.clone()
    };
    let e = said(&p, strange).unwrap_err();
    assert!(e.contains("does not speak \"hi\""), "{e}");
    // The graphics card does one thing at a time.
    let _busy = alone(&p.0).unwrap();
    let next = Say {
        say: "Noch einer.".into(),
        ..calm
    };
    assert!(said(&p, next).unwrap_err().contains("already"));
}

#[test]
fn a_voice_that_was_not_fetched_is_never_replaced_by_another_one() {
    let p = place("here-none");
    let e = said(&p, of("Hello.")).unwrap_err();
    assert!(e.contains("Settings, under AI models"), "{e}");
}
