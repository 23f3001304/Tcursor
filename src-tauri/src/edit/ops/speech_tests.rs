use super::*;
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::speech::fake::said;

fn say(doc: &mut EditDoc, start_ms: u32, text: &str) {
    let with = SoundChange {
        speech: Some(Box::new(said(text))),
        ..SoundChange::default()
    };
    let op = EditOp::AddSound {
        kind: SPEECH.into(),
        start_ms,
        end_ms: 0,
        with,
    };
    apply(doc, op);
}

fn update(doc: &mut EditDoc, id: &str, with: SoundChange) {
    apply(
        doc,
        EditOp::UpdateSound {
            id: id.into(),
            with,
        },
    );
}

fn pulled(start_ms: Option<u32>, end_ms: Option<u32>) -> SoundChange {
    SoundChange {
        start_ms,
        end_ms,
        ..SoundChange::default()
    }
}

fn film(ms: u32) -> EditDoc {
    EditDoc {
        clip_ms: ms,
        ..EditDoc::default()
    }
}

fn span(doc: &EditDoc, id: &str) -> (u32, u32) {
    let s = doc.sounds.iter().find(|s| s.id == id).unwrap();
    (s.start_ms, s.end_ms)
}

fn heard(doc: &EditDoc, id: &str) -> String {
    let s = doc.sounds.iter().find(|s| s.id == id).unwrap();
    let words = s.speech.as_deref().unwrap().said();
    words.map(|w| w.text).collect::<Vec<_>>().join(" ")
}

#[test]
fn it_lasts_as_long_as_it_lasts() {
    let mut doc = film(20_000);
    say(&mut doc, 1_000, "one two three four");
    assert_eq!(span(&doc, "snd0"), (1_000, 3_000));
    let speed = EditOp::SetSpeed {
        start_ms: 0,
        end_ms: 10_000,
        factor: 2.0,
    };
    apply(&mut doc, speed);
    // Two seconds of film are four of the recording now.
    let (from, to) = span(&doc, "snd0");
    assert_eq!(from, 1_000);
    assert!(to.abs_diff(5_000) <= 2, "{to}");
}

#[test]
fn pulling_an_end_leaves_words_away_and_brings_them_back() {
    let mut doc = film(20_000);
    say(&mut doc, 1_000, "one two three four");
    update(&mut doc, "snd0", pulled(Some(1_500), Some(3_000)));
    assert_eq!(
        (span(&doc, "snd0"), heard(&doc, "snd0").as_str()),
        ((1_500, 3_000), "two three four")
    );
    update(&mut doc, "snd0", pulled(None, Some(2_500)));
    assert_eq!(
        (span(&doc, "snd0"), heard(&doc, "snd0").as_str()),
        ((1_500, 2_500), "two three")
    );
    update(&mut doc, "snd0", pulled(None, Some(9_000)));
    update(&mut doc, "snd0", pulled(Some(0), Some(3_000)));
    assert_eq!(
        (span(&doc, "snd0"), heard(&doc, "snd0").as_str()),
        ((1_000, 3_000), "one two three four")
    );
    assert_eq!(doc.sounds[0].speech.as_deref().unwrap().part, None);
    // Both ends at once is a move.
    update(&mut doc, "snd0", pulled(Some(4_000), Some(6_000)));
    assert_eq!(
        (span(&doc, "snd0"), heard(&doc, "snd0").as_str()),
        ((4_000, 6_000), "one two three four")
    );
}

#[test]
fn it_can_be_cut_in_two() {
    let mut doc = film(20_000);
    say(&mut doc, 1_000, "one two three four");
    let split = |at_ms| EditOp::SplitSpeech {
        id: "snd0".into(),
        at_ms,
    };
    apply(&mut doc, split(1_050));
    assert_eq!(doc.sounds.len(), 1, "too near to the edge");
    apply(&mut doc, split(2_000));
    assert_eq!(
        (heard(&doc, "snd0"), heard(&doc, "snd1")),
        ("one two".into(), "three four".into())
    );
    assert_eq!(
        (span(&doc, "snd0"), span(&doc, "snd1")),
        ((1_000, 2_000), (2_000, 3_000))
    );
}

#[test]
fn on_a_recording_what_is_said_afterwards_makes_room() {
    let mut doc = film(20_000);
    say(&mut doc, 1_000, "one two");
    say(&mut doc, 2_200, "three four");
    say(&mut doc, 9_000, "five");
    let longer = SoundChange {
        speech: Some(Box::new(said("one two and a half more"))),
        ..SoundChange::default()
    };
    update(&mut doc, "snd0", longer);
    assert_eq!(span(&doc, "snd0"), (1_000, 4_000));
    assert_eq!(span(&doc, "snd1"), (4_000, 5_000));
    assert_eq!(span(&doc, "snd2"), (9_000, 9_500));
}

#[test]
fn on_a_scene_everything_goes_along_with_the_words() {
    let mut doc = film(10_000);
    let scene = |ms| EditOp::AddScene { at_ms: None, ms };
    apply(&mut doc, scene(3_000));
    apply(&mut doc, scene(2_000));
    say(&mut doc, 10_500, "one two three four");
    let text = |start_ms, end_ms| EditOp::AddLook {
        look: crate::edit::words::FREE_TEXT.into(),
        start_ms,
        end_ms,
        with: Default::default(),
    };
    // One stands on "three", the other on the next scene.
    apply(&mut doc, text(11_500, 12_000));
    apply(&mut doc, text(13_000, 14_000));
    let longer = SoundChange {
        speech: Some(Box::new(said("one or even two three four"))),
        ..SoundChange::default()
    };
    update(&mut doc, "snd0", longer);
    assert_eq!(span(&doc, "snd0"), (10_500, 13_500));
    let looks: Vec<(u32, u32)> = doc.looks.iter().map(|k| (k.start_ms, k.end_ms)).collect();
    assert_eq!(looks, [(12_500, 13_000), (14_000, 15_000)]);
    let scenes: Vec<(u32, u32)> = doc.clips[1..]
        .iter()
        .map(|c| (c.src_in_ms, c.src_out_ms))
        .collect();
    assert_eq!(scenes, [(10_000, 14_000), (14_000, 16_000)]);
}

#[test]
fn a_file_from_somewhere_else_is_not_taken() {
    let mut doc = film(10_000);
    let bad = Speech {
        file: "../../secret.wav".into(),
        ..said("one two")
    };
    let with = SoundChange {
        speech: Some(Box::new(bad)),
        ..SoundChange::default()
    };
    let op = EditOp::AddSound {
        kind: SPEECH.into(),
        start_ms: 0,
        end_ms: 0,
        with,
    };
    apply(&mut doc, op);
    assert!(doc.sounds.is_empty());
}
