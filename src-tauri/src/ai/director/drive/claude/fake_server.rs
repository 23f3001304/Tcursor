use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

// What the fake service answers: a status with a body, or a stream that may stay open.
pub enum Say {
    Json(u16, &'static str, Value),
    Stream(Vec<Value>),
    Hang(Vec<Value>),
}

#[derive(Clone, Debug)]
pub struct Asked {
    pub head: String,
    pub body: Value,
}

pub struct Fake {
    pub host: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

fn request(s: &TcpStream) -> Option<Asked> {
    let mut r = BufReader::new(s.try_clone().ok()?);
    let (mut head, mut len) = (String::new(), 0);
    loop {
        let mut line = String::new();
        r.read_line(&mut line).ok().filter(|n| *n > 0)?;
        if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
            len = n.trim().parse().ok()?;
        }
        if line.trim().is_empty() {
            break;
        }
        head += &line.to_lowercase();
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body).ok()?;
    Some(Asked {
        head,
        body: serde_json::from_slice(&body).ok()?,
    })
}

fn stream(s: &mut TcpStream, events: &[Value]) {
    let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
    let mut text = head.to_string();
    for e in events {
        text += &format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap());
    }
    let _ = s.write_all(text.as_bytes());
    let _ = s.flush();
}

fn answer(mut s: TcpStream, say: &Say) {
    match say {
        Say::Json(status, extra, body) => {
            let body = body.to_string();
            let len = body.len();
            let _ = write!(
                s,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {len}\r\n{extra}\r\n{body}"
            );
        }
        Say::Stream(events) => stream(&mut s, events),
        Say::Hang(events) => {
            stream(&mut s, events);
            let _ = s.read(&mut [0; 1]);
        }
    }
}

impl Fake {
    // Gives these answers in turn, one for each request, and remembers what it was asked.
    pub fn new(answers: Vec<Say>) -> Self {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let host = format!("http://{}", l.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = asked.clone();
        std::thread::spawn(move || {
            for say in answers {
                let Ok((s, _)) = l.accept() else { return };
                let Some(a) = request(&s) else { return };
                seen.lock().unwrap().push(a);
                answer(s, &say);
            }
        });
        Self { host, asked }
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

fn block(i: usize, b: &Value) -> Vec<Value> {
    let start = |b: Value| json!({"type": "content_block_start", "index": i, "content_block": b});
    let delta = |d: Value| json!({"type": "content_block_delta", "index": i, "delta": d});
    let mut out = match b["type"].as_str().unwrap() {
        "text" => vec![
            start(json!({"type": "text", "text": ""})),
            delta(json!({"type": "text_delta", "text": b["text"]})),
        ],
        "thinking" => vec![
            start(json!({"type": "thinking", "thinking": "", "signature": ""})),
            delta(json!({"type": "signature_delta", "signature": b["signature"]})),
        ],
        "tool_use" => {
            let mut first = b.clone();
            first["input"] = json!({});
            let input = b["input"].to_string();
            let (a, z) = input.split_at(input.len() / 2);
            let part = |p: &str| delta(json!({"type": "input_json_delta", "partial_json": p}));
            vec![start(first), part(""), part(a), part(z)]
        }
        _ => vec![start(b.clone())],
    };
    out.push(json!({"type": "content_block_stop", "index": i}));
    out
}

// The events of one answer, as the service sends them.
pub fn events(stop: &str, blocks: &[Value]) -> Vec<Value> {
    let usage = json!({"input_tokens": 100, "cache_creation_input_tokens": 20,
        "cache_read_input_tokens": 5_000, "output_tokens": 1});
    let mut out = vec![
        json!({"type": "message_start", "message": {"role": "assistant", "usage": usage}}),
        json!({"type": "ping"}),
    ];
    out.extend(blocks.iter().enumerate().flat_map(|(i, b)| block(i, b)));
    let said = json!({"stop_reason": stop});
    let usage = json!({"output_tokens": 30});
    out.push(json!({"type": "message_delta", "delta": said, "usage": usage}));
    out.push(json!({"type": "message_stop"}));
    out
}

pub fn call(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}
