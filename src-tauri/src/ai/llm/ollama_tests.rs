use super::*;
use crate::ai::error::AiErrorKind;
use crate::ai::llm::node::typed;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{channel, Receiver};

const PATIENCE: Duration = Duration::from_secs(5);

fn server(answers: Vec<(u16, &'static str)>) -> (String, Receiver<serde_json::Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for (code, body) in answers {
            let (mut s, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 4096];
            let sent = loop {
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&got).to_string();
                let Some((head, rest)) = text.split_once("\r\n\r\n") else {
                    continue;
                };
                let long = head
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length: ")?
                            .parse()
                            .ok()
                    })
                    .unwrap_or(0);
                if rest.len() >= long || n == 0 {
                    break rest.to_string();
                }
            };
            let _ = tx.send(serde_json::from_str(&sent).unwrap_or_default());
            let _ = write!(
                s,
                "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (host, rx)
}

fn turn<'a>(shape: &'a Node, images: &'a [String]) -> Turn<'a> {
    Turn {
        model: "m",
        system: "sys",
        user: "transcript",
        images,
        shape,
        window: 10_240,
        thinks: true,
    }
}
const FINE: &str = r#"{"message":{"role":"assistant","content":"{\"edits\":[]}"}}"#;

#[test]
fn a_request_carries_the_shape_the_window_and_stays_loaded() {
    let (host, rx) = server(vec![(200, FINE)]);
    let (shape, images) = (typed("object"), ["QUJD".to_string()]);
    let got = chat_at(&host, &turn(&shape, &images), PATIENCE).unwrap();
    assert_eq!(got, r#"{"edits":[]}"#);
    let v = rx.recv().unwrap();
    assert_eq!(v["format"]["type"], "object");
    assert_eq!(v["options"]["num_ctx"], 10_240);
    assert_eq!(v["options"]["num_predict"], ANSWER_TOKENS);
    assert!(v["options"]["temperature"].as_f64().unwrap() < 0.3);
    assert_eq!((&v["stream"], &v["think"]), (&false.into(), &false.into()));
    assert_eq!(v["keep_alive"], KEEP_ALIVE);
    assert_eq!(v["messages"][1]["images"][0], "QUJD");
    assert!(v.get("images").is_none(), "images go on the message");
    assert!(v["messages"][0].get("images").is_none());
}

#[test]
fn a_plain_model_is_sent_no_pictures_and_no_word_about_thinking() {
    let shape = typed("object");
    let mut t = turn(&shape, &[]);
    t.thinks = false;
    let v = serde_json::to_value(body(&t, Format::Any("json"))).unwrap();
    assert!(v["messages"][1].get("images").is_none());
    assert!(v.get("think").is_none(), "older servers refuse the key");
    assert_eq!(v["format"], "json");
}

#[test]
fn a_server_that_refuses_the_shape_is_asked_again_for_plain_json() {
    let refusal = r#"{"error":"JSON schema conversion failed: unrecognized schema"}"#;
    let (host, rx) = server(vec![(400, refusal), (200, FINE)]);
    let shape = typed("object");
    assert!(chat_at(&host, &turn(&shape, &[]), PATIENCE).is_ok());
    assert!(rx.recv().unwrap()["format"].is_object());
    assert_eq!(rx.recv().unwrap()["format"], "json");
}

#[test]
fn each_failure_says_which_it_is() {
    let shape = typed("object");
    let fail = |code, body| {
        let (host, _rx) = server(vec![(code, body)]);
        chat_at(&host, &turn(&shape, &[]), PATIENCE).unwrap_err()
    };
    assert_eq!(fail(404, "{}"), AiError::model_missing("m"));
    assert_eq!(
        fail(500, r#"{"error":"model requires more system memory"}"#),
        AiError::out_of_memory()
    );
    assert_eq!(fail(500, r#"{"error":"boom"}"#), AiError::refused(500));
    assert_eq!(fail(200, "not json"), AiError::unreadable());
}

#[test]
fn nobody_listening_is_offline_and_no_answer_is_too_slow() {
    let shape = typed("object");
    let free = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = format!("http://{}", free.local_addr().unwrap());
    let slow = chat_at(&host, &turn(&shape, &[]), Duration::from_millis(200)).unwrap_err();
    assert_eq!(slow, AiError::timed_out());
    drop(free);
    let off = chat_at(&host, &turn(&shape, &[]), PATIENCE).unwrap_err();
    assert_eq!(off.kind, AiErrorKind::Offline);
    assert_eq!(list_at(&host).unwrap_err().kind, AiErrorKind::Offline);
}

#[test]
fn models_made_for_one_job_are_offered_last_and_embedders_never() {
    let tags = r#"{"models":[{"name":"some-caption:8b"},{"name":"nomic-embed-text"},{"name":"hf.co/someone/chat:9b"},{"name":"chat:9b"}]}"#;
    let (host, _rx) = server(vec![(200, tags)]);
    assert_eq!(
        list_at(&host).unwrap(),
        ["chat:9b", "hf.co/someone/chat:9b", "some-caption:8b"]
    );
}
