use super::google::shape;
use super::{Google, Openai, Tripo};
use crate::make::clean::Pixels;
use crate::make::engine::{Engine, Order};
use crate::make::fake::{ball, triangle};
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use crate::process::fake_http::{Answer, Fake};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

const KEY: &str = "sk-secret-of-a-test";

fn key() -> Secret {
    Secret::new(KEY).unwrap()
}

fn order<'a>(like: &'a [Vec<u8>], clear: bool) -> Order<'a> {
    Order {
        text: "a red ring",
        size: [1024, 1024],
        seed: 1,
        like,
        clear,
        tile: false,
        room: Path::new("."),
    }
}

fn answer(status: u16, body: Value) -> Answer {
    Answer::new(status, body.to_string())
}

fn png() -> Vec<u8> {
    ball(64, 64, 0).png()
}

fn google(f: &Fake) -> Google {
    let mut g = Google::new(key());
    g.host = f.host.clone();
    g
}

fn openai(f: &Fake) -> Openai {
    let mut o = Openai::new(key());
    o.host = f.host.clone();
    o
}

fn failed(status: u16, body: Value) -> (String, usize) {
    let f = Fake::new(move |_, _| answer(status, body.clone()));
    let said = google(&f).make(&order(&[], false), &Watch::default());
    (said.unwrap_err(), f.asked().len())
}

#[test]
fn google_gets_the_words_and_pictures_and_keeps_nothing() {
    let own = STANDARD.encode(png());
    let f = Fake::new(move |_, _| {
        let image = json!({"type": "image", "mime_type": "image/png", "data": own});
        answer(
            200,
            json!({"steps": [
                {"type": "thought", "content": []},
                {"type": "model_output", "content": [{"type": "text", "text": "Here"}, image]}
            ]}),
        )
    });
    let like = [png()];
    let out = google(&f)
        .make(&order(&like, true), &Watch::default())
        .unwrap();
    assert!(Pixels::read(&out).is_some());
    let a = &f.asked()[0];
    assert!(a.head.starts_with("POST /v1beta/interactions HTTP"));
    assert_eq!(a.header("x-goog-api-key").as_deref(), Some(KEY));
    let b = a.json();
    assert_eq!(b["store"], false);
    assert_eq!(b["input"][0]["text"], "a red ring");
    assert_eq!(b["input"][1]["data"], STANDARD.encode(png()));
    assert_eq!(b["response_format"]["aspect_ratio"], "1:1");
    assert_eq!(b["response_format"]["background"], "transparent");
    assert!(!b.to_string().contains(KEY));
}

#[test]
fn a_size_becomes_the_shape_that_is_nearest() {
    assert_eq!(shape([1536, 864]), "16:9");
    assert_eq!(shape([832, 1216]), "2:3");
    assert_eq!(shape([1024, 1024]), "1:1");
}

#[test]
fn openai_paints_from_words_and_changes_what_it_is_shown() {
    let own = STANDARD.encode(png());
    let f = Fake::new(move |_, _| answer(200, json!({"data": [{"b64_json": own}]})));
    let o = openai(&f);
    o.make(&order(&[], true), &Watch::default()).unwrap();
    o.make(&order(&[png()], false), &Watch::default()).unwrap();
    let all = f.asked();
    assert!(all[0].head.starts_with("POST /v1/images/generations HTTP"));
    let bearer = format!("Bearer {KEY}");
    assert_eq!(all[0].header("authorization"), Some(bearer));
    assert_eq!(all[0].json()["size"], "1024x1024");
    assert_eq!(all[0].json()["background"], "transparent");
    assert!(all[1].head.starts_with("POST /v1/images/edits HTTP"));
    let shown = all[1].json()["images"][0]["image_url"].clone();
    assert!(shown
        .as_str()
        .unwrap()
        .starts_with("data:image/png;base64,"));
}

#[test]
fn what_goes_wrong_is_said_in_plain_words_and_not_paid_twice() {
    let e = |code: &str| json!({"error": {"code": code, "message": "something odd"}});
    let (said, n) = failed(401, e("authentication"));
    assert!(
        said.contains("Google does not accept the key") && n == 1,
        "{said}"
    );
    assert!(!said.contains(KEY));
    assert!(failed(402, e("payment_required"))
        .0
        .contains("no credit left"));
    assert!(failed(400, e("image_safety"))
        .0
        .contains("does not make this"));
    let (said, n) = failed(500, e("api_error"));
    assert!(said.contains("It said: something odd") && n == 1, "{said}");
    assert!(failed(200, json!({"steps": []}))
        .0
        .contains("does not make this"));

    let f = Fake::new(|_, _| answer(400, json!({"error": {"code": "moderation_blocked"}})));
    let said = openai(&f).make(&order(&[], false), &Watch::default());
    assert!(said.unwrap_err().contains("OpenAI does not make this"));

    let f = Fake::new(|_, _| Answer {
        cut: Some(3),
        ..Answer::new(200, vec![b'{'; 100])
    });
    let said = openai(&f).make(&order(&[], false), &Watch::default());
    assert!(said.unwrap_err().contains("did not answer"));
    assert_eq!(f.asked().len(), 1, "it may have been paid already");
}

#[test]
fn a_busy_service_is_asked_again() {
    let own = STANDARD.encode(png());
    let f = Fake::new(move |n, _| match n {
        0 => Answer {
            head: "retry-after: 0\r\n".into(),
            ..answer(429, json!({"error": {"code": "rate_limit_exceeded"}}))
        },
        _ => answer(200, json!({"data": [{"b64_json": own}]})),
    });
    openai(&f)
        .make(&order(&[], false), &Watch::default())
        .unwrap();
    assert_eq!(f.asked().len(), 2);
}

fn tripo(f: &Fake) -> Tripo {
    let mut t = Tripo::new(key());
    (t.host, t.pace) = (f.host.clone(), Duration::from_millis(5));
    t
}

#[test]
fn tripo_gets_the_picture_and_the_file_is_fetched_without_the_key() {
    let host = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let own = host.clone();
    let f = Fake::new(move |n, a| {
        let way = a.head.split(' ').nth(1).unwrap_or_default().to_string();
        let data = |v: Value| answer(200, json!({"code": 0, "data": v}));
        match way.as_str() {
            "/files" => data(json!({"file_token": "tok"})),
            "/generation/image-to-model" => data(json!({"task_id": "t1"})),
            "/tasks/t1" if n < 4 => data(json!({"status": "running", "progress": 40})),
            "/tasks/t1" => {
                let url = format!("{}/thing.glb", own.lock().unwrap());
                data(json!({"status": "success", "output": {"model_url": url}}))
            }
            _ => Answer::new(200, triangle()),
        }
    });
    *host.lock().unwrap() = f.host.clone();
    let like = [png()];
    let out = tripo(&f)
        .make(&order(&like, true), &Watch::default())
        .unwrap();
    assert_eq!(out, triangle());
    let all = f.asked();
    let sent = String::from_utf8_lossy(&all[0].body).into_owned();
    assert!(sent.contains("name=\"file\"; filename=\"picture.png\""));
    assert!(all[0].body.windows(png().len()).any(|w| w == png()));
    assert_eq!(all[1].json()["input"], "tok");
    assert_eq!(all[1].json()["face_limit"], 100_000);
    assert_eq!(all.last().unwrap().header("authorization"), None);
}

#[test]
fn tripo_says_why_not() {
    let f = Fake::new(|_, _| answer(403, json!({"code": 2010, "message": "no credit"})));
    let said = tripo(&f).make(&order(&[png()], true), &Watch::default());
    assert!(said.unwrap_err().contains("no credit left at Tripo"));
}
