use super::Which;
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use serde_json::Value;
use std::io::Read;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

const CONNECT: Duration = Duration::from_secs(15);
// A picture in good quality takes a service a minute or two, and nothing is heard in between.
const SILENCE: Duration = Duration::from_secs(300);
const LOOK_UP: Duration = Duration::from_millis(50);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
const TRIES: u32 = 4;
const MOST_BYTES: u64 = 256 << 20;

#[derive(Clone)]
pub enum Body {
    None,
    Json(Value),
    // One PNG, as a form sends a file.
    Png(Vec<u8>),
}

#[derive(Clone)]
pub struct Call {
    pub url: String,
    // INVARIANT: a key goes only to the service it belongs to, and never into an address.
    pub key: Option<(&'static str, Secret)>,
    pub more: Vec<(&'static str, &'static str)>,
    pub body: Body,
}

// What went wrong, in the words all services share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    Key,
    Money,
    Busy,
    Refused,
    Other,
}

// Reads what a service says about a mistake: the status and the body.
pub type Reads = fn(u16, &Value) -> Bad;

pub fn words(of: Which, bad: Bad, said: &str) -> String {
    let name = of.name();
    match bad {
        Bad::Key => format!(
            "{name} does not accept the key. Put it in again in Settings, under Pictures and voices."
        ),
        Bad::Money => format!("There is no credit left at {name}. Add some there and try again."),
        Bad::Busy => format!("{name} has too much to do right now. Try again in a minute."),
        Bad::Refused => format!("{name} does not make this. Say it in other words."),
        Bad::Other if said.is_empty() => format!("{name} could not make it. Try again."),
        Bad::Other => {
            let said: String = said.chars().take(200).collect();
            format!("{name} could not make it. It said: {said}")
        }
    }
}

enum Got {
    Bytes(Vec<u8>),
    Bad(u16, Option<Duration>, Value),
    // Nothing came back.
    Lost,
}

fn once(c: &Call) -> Got {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(CONNECT)
        .timeout_read(SILENCE)
        .build();
    let mut r = match c.body {
        Body::None => agent.get(&c.url),
        _ => agent.post(&c.url),
    };
    if let Some((name, key)) = &c.key {
        let bearer = *name == "Authorization";
        let value = format!("{}{}", if bearer { "Bearer " } else { "" }, key.reveal());
        r = r.set(name, &value);
    }
    for (name, value) in &c.more {
        r = r.set(name, value);
    }
    let sent = match &c.body {
        Body::None => r.call(),
        Body::Json(v) => r
            .set("Content-Type", "application/json")
            .send_string(&v.to_string()),
        Body::Png(png) => {
            const EDGE: &str = "tc-7d1f0c52a9e34b68";
            let head = format!("--{EDGE}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"picture.png\"\r\nContent-Type: image/png\r\n\r\n");
            let body = [
                head.as_bytes(),
                png,
                format!("\r\n--{EDGE}--\r\n").as_bytes(),
            ]
            .concat();
            r.set(
                "Content-Type",
                &format!("multipart/form-data; boundary={EDGE}"),
            )
            .send_bytes(&body)
        }
    };
    match sent {
        Ok(a) => {
            let mut bytes = Vec::new();
            let whole = a.into_reader().take(MOST_BYTES).read_to_end(&mut bytes);
            whole.map_or(Got::Lost, |_| Got::Bytes(bytes))
        }
        Err(ureq::Error::Status(status, a)) => {
            let wait = a.header("retry-after").and_then(|s| s.parse().ok());
            let body = a.into_json().unwrap_or_default();
            Got::Bad(status, wait.map(Duration::from_secs), body)
        }
        Err(ureq::Error::Transport(_)) => Got::Lost,
    }
}

// The request runs beside the caller, so that Stop works at once.
fn beside(c: &Call, w: &Watch) -> Result<Got, String> {
    let (to, got) = channel();
    let c = c.clone();
    std::thread::spawn(move || drop(to.send(once(&c))));
    loop {
        match got.recv_timeout(LOOK_UP) {
            Ok(got) => return Ok(got),
            Err(RecvTimeoutError::Timeout) => w.check()?,
            Err(RecvTimeoutError::Disconnected) => return Ok(Got::Lost),
        }
    }
}

pub fn said(body: &Value) -> &str {
    let at = |v: &'static str| body.pointer(v).and_then(Value::as_str);
    let all = ["/error/message", "/message", "/detail/message"];
    all.into_iter().find_map(at).unwrap_or_default()
}

// Sends it and waits for the answer. INVARIANT: something that is paid for is asked again only when the
// service itself said that it did not begin. When an answer got lost it may have been paid already.
pub fn send(of: Which, c: &Call, bad: Reads, w: &Watch) -> Result<Vec<u8>, String> {
    let free = matches!(c.body, Body::None);
    let mut wait = Duration::from_secs(2);
    for tried in 1.. {
        let (pause, why) = match beside(c, w)? {
            Got::Bytes(b) => return Ok(b),
            Got::Bad(status, pause, body) => {
                let what = bad(status, &body);
                let why = words(of, what, said(&body));
                if what != Bad::Busy {
                    return Err(why);
                }
                (pause, why)
            }
            Got::Lost => {
                let why = format!("{} did not answer. Check your connection.", of.name());
                if !free {
                    return Err(why);
                }
                (None, why)
            }
        };
        if tried == TRIES {
            return Err(why);
        }
        w.rest(pause.unwrap_or(wait).min(LONGEST_PAUSE))?;
        wait *= 2;
    }
    Err(words(of, Bad::Busy, ""))
}

pub fn json(of: Which, c: &Call, bad: Reads, w: &Watch) -> Result<Value, String> {
    let bytes = send(of, c, bad, w)?;
    serde_json::from_slice(&bytes).map_err(|_| words(of, Bad::Other, ""))
}

pub fn unpacked(of: Which, base64: Option<&str>) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let read = |s: &str| base64::engine::general_purpose::STANDARD.decode(s).ok();
    let bytes = base64.and_then(read).filter(|b| !b.is_empty());
    bytes.ok_or_else(|| words(of, Bad::Other, ""))
}

pub fn packed(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}
