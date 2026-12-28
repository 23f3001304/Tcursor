use super::*;
use crate::edit::speech::Speech;
use crate::make::fake::Place;
use crate::make::voice::job::Job;
use crate::make::voice::keep::Kept;
use crate::ports::voice::fake::{hum, wav, RATE};
use crate::process::fake_http::{Answer, Asked, Fake};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};

const KEY: &str = "sk-secret-of-a-test";

fn key() -> crate::ports::secrets::Secret {
    crate::ports::secrets::Secret::new(KEY).unwrap()
}

fn answer(status: u16, body: Value) -> Answer {
    Answer::new(status, body.to_string())
}

fn calm(say: &str) -> Say {
    Say {
        say: say.into(),
        how: "calm".into(),
        language: "en-US".into(),
        ..Say::default()
    }
}

fn said(p: &Place, speaker: Box<dyn Speaker>, of: Say) -> Result<Speech, String> {
    let voice = voice(&speaker.voices()?, &of, "")?;
    let job = Job {
        speaker,
        voice,
        of,
        kept: Kept(p.0.voices()),
        ear: None,
        w: &Watch::default(),
        room: &p.0.own,
    };
    job.run()
}

fn eleven(f: &Fake) -> Box<dyn Speaker> {
    let mut e = eleven::Eleven::new(key());
    e.host = f.host.clone();
    Box::new(e)
}

// The voices of an account, and each text hummed with the time of every letter of it.
fn account(broken: usize) -> impl Fn(usize, &Asked) -> Answer {
    move |n, a| {
        if a.head.starts_with("GET /v2/voices") {
            let labels = json!({"gender": "male", "descriptive": "calm", "accent": "british"});
            return answer(
                200,
                json!({"voices": [
                    {"name": "Me", "voice_id": "me", "category": "cloned"},
                    {"name": "George", "voice_id": "g1", "category": "premade", "labels": labels},
                ]}),
            );
        }
        if n == broken {
            return answer(
                500,
                json!({"detail": {"status": "x", "message": "a bad day"}}),
            );
        }
        let text = a.json()["text"].as_str().unwrap().to_string();
        let heard = text.trim_start_matches("[calm] ");
        let (x, marks) = hum(heard, RATE, 1.0);
        let before = text.len() - heard.len();
        let begins = |i: usize| {
            let own = marks.iter().rev().find(|m| m.0 + before <= i);
            own.map_or(0.0, |m| m.1 as f64 / RATE as f64)
        };
        let starts: Vec<f64> = (0..text.len()).map(begins).collect();
        answer(
            200,
            json!({
                "audio_base64": STANDARD.encode(wav(&x, RATE)),
                "alignment": {"character_start_times_seconds": starts},
            }),
        )
    }
}

#[test]
fn elevenlabs_says_when_it_says_each_word() {
    let p = Place::new("eleven");
    let f = Fake::new(account(99));
    let voices = eleven(&f).voices().unwrap();
    // A copied voice is not offered.
    assert_eq!(voices.len(), 1);
    assert_eq!(voices[0].about, "Male, calm, british");
    let own = said(&p, eleven(&f), calm("One two three.")).unwrap();
    assert!(!own.guessed);
    let begins: Vec<u32> = own.words.iter().map(|w| w.start_ms).collect();
    let (_, marks) = hum("One two three.", RATE, 1.0);
    let first = own.words[0].start_ms;
    for (at, (_, n)) in begins.iter().zip(&marks) {
        let real = ((n - marks[0].1) * 1000 / RATE as usize) as u32 + first;
        assert!(at.abs_diff(real) <= 1, "{at} for {real}");
    }
    let last = f.asked().pop().unwrap();
    assert!(last
        .head
        .starts_with("POST /v1/text-to-speech/g1/with-timestamps?output_format=wav_24000 "));
    assert_eq!(last.header("xi-api-key").as_deref(), Some(KEY));
    let body = last.json();
    assert_eq!(body["text"], "[calm] One two three.");
    assert_eq!(
        (&body["model_id"], &body["language_code"]),
        (&"eleven_v4".into(), &"en".into())
    );
}

#[test]
fn what_was_paid_for_is_kept_when_a_later_sentence_does_not_work() {
    let p = Place::new("eleven-half");
    let f = Fake::new(account(2));
    let text = "The first one. The second one.";
    let e = said(&p, eleven(&f), calm(text)).unwrap_err();
    assert!(e.contains("a bad day"), "{e}");
    assert_eq!(f.asked().len(), 3, "it is not asked again by itself");
    said(&p, eleven(&f), calm(text)).unwrap();
    let texts = f.asked();
    let texts = texts.iter().skip(4).map(|a| a.json()["text"].clone());
    assert_eq!(texts.collect::<Vec<_>>(), ["[calm] The second one."]);
}

#[test]
fn an_empty_account_and_an_empty_purse_are_named() {
    let failed = |status, body: Value| {
        let f = Fake::new(move |_, _| answer(status, body.clone()));
        eleven(&f).voices().unwrap_err()
    };
    assert!(failed(200, json!({"voices": []})).contains("no voice"));
    assert!(failed(401, json!({"detail": {"status": "invalid_api_key"}})).contains("the key"));
    assert!(failed(401, json!({"detail": {"status": "quota_exceeded"}})).contains("credit"));
}

#[test]
fn google_gets_the_words_apart_from_how_to_say_them_and_keeps_nothing() {
    let p = Place::new("google-voice");
    let f = Fake::new(|_, a| {
        let text = a.json()["input"][0]["content"][0]["text"].clone();
        let (x, _) = hum(text.as_str().unwrap(), RATE, 1.0);
        let audio = json!({"type": "audio", "data": STANDARD.encode(wav(&x, RATE))});
        answer(
            200,
            json!({"steps": [{"type": "model_output", "content": [audio]}]}),
        )
    });
    let mut g = google::Google::new(key());
    g.host = f.host.clone();
    let own = said(&p, Box::new(g), calm("One two three.")).unwrap();
    assert!(own.guessed);
    assert_eq!(own.of.voice, "Charon");
    let a = &f.asked()[0];
    assert!(a.head.starts_with("POST /v1beta/interactions HTTP"));
    assert_eq!(a.header("x-goog-api-key").as_deref(), Some(KEY));
    let b = a.json();
    assert_eq!(b["store"], false);
    assert_eq!(
        b["generation_config"]["speech_config"][0]["voice"],
        "Charon"
    );
    let said = &b["input"][0]["content"][0];
    assert_eq!(said["text"], "One two three.");
    assert_eq!(said["annotations"][0]["style"], "calm");
}
