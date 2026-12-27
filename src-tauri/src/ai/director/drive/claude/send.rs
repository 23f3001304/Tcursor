use super::stream::{read, Answer};
use super::Claude;
use crate::ai::error::AiError;
use serde_json::Value;
use std::io::BufReader;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const API_VERSION: &str = "2026-10-21";
pub const FALLBACK: &str = "server-side-fallback-2026-07-01";
const TRIES: u32 = 6;
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
const CONNECT: Duration = Duration::from_secs(15);
// The service sends a sign of life every few seconds while the model thinks.
const SILENCE: Duration = Duration::from_secs(120);
const LOOK_UP: Duration = Duration::from_millis(50);

#[derive(Debug, PartialEq)]
pub enum Fault {
    Final(AiError),
    // Worth another try, after so long if the service said so.
    Again(Option<Duration>, AiError),
}

fn status_of(kind: &str) -> u16 {
    match kind {
        "invalid_request_error" => 400,
        "authentication_error" => 401,
        "billing_error" => 402,
        "permission_error" => 403,
        "not_found_error" => 404,
        "request_too_large" => 413,
        "rate_limit_error" => 429,
        "timeout_error" => 504,
        "overloaded_error" => 529,
        _ => 500,
    }
}

// INVARIANT: what went wrong is read from the status, the type and the code, never from the words.
// A spending limit comes as a rate limit, and waiting for it to pass would take until next month.
pub fn fault(status: u16, wait: Option<Duration>, again: Option<bool>, error: &Value) -> Fault {
    let kind = error["type"].as_str().unwrap_or_default();
    let status = if status == 0 { status_of(kind) } else { status };
    let spent = error["details"]["error_code"] == "enforced_spend_limit_reached";
    let said = error["message"].as_str().unwrap_or_default();
    let what = match status {
        401 => AiError::wrong_key(),
        402 => AiError::no_credit(),
        403 | 404 => AiError::not_allowed(),
        429 if spent => AiError::no_credit(),
        408 | 409 | 429 | 500.. => AiError::busy(),
        _ if said.is_empty() => AiError::unreadable(),
        _ => AiError::turned_down(said),
    };
    let worth = matches!(status, 408 | 409 | 429 | 500..) && !spent;
    if again.unwrap_or(worth) && !spent {
        Fault::Again(wait, what)
    } else {
        Fault::Final(what)
    }
}

fn refused(status: u16, r: ureq::Response) -> Fault {
    let secs = r.header("retry-after").and_then(|s| s.parse().ok());
    let again = r.header("x-should-retry").map(|s| s == "true");
    let body: Value = r.into_json().unwrap_or_default();
    fault(
        status,
        secs.map(Duration::from_secs_f32),
        again,
        &body["error"],
    )
}

fn post(c: &Claude, body: &str, gone: &AtomicBool) -> Result<Answer, Fault> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(CONNECT)
        .timeout_read(SILENCE)
        .build();
    let mut request = agent
        .post(&format!("{}/v1/messages", c.host))
        .set("content-type", "application/json")
        .set("anthropic-version", API_VERSION)
        .set("x-api-key", c.key.reveal());
    if c.falls_back() {
        request = request.set("anthropic-beta", FALLBACK);
    }
    match request.send_string(body) {
        Ok(r) => read(BufReader::new(r.into_reader()), gone),
        Err(ureq::Error::Status(status, r)) => Err(refused(status, r)),
        Err(ureq::Error::Transport(_)) => Err(Fault::Again(None, AiError::no_answer())),
    }
}

// The request runs beside the caller, so that Stop works at once and not at the next word.
fn once(c: &Claude, body: &Arc<String>, stop: &AtomicBool) -> Result<Answer, Fault> {
    let (tx, rx) = mpsc::channel();
    let gone = Arc::new(AtomicBool::new(false));
    let (c, body, left) = (c.clone(), body.clone(), gone.clone());
    std::thread::spawn(move || {
        let _ = tx.send(post(&c, &body, &left));
    });
    loop {
        match rx.recv_timeout(LOOK_UP) {
            Ok(answer) => return answer,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(Fault::Final(AiError::crashed()))
            }
            Err(mpsc::RecvTimeoutError::Timeout) if stop.load(Ordering::Relaxed) => {
                gone.store(true, Ordering::Relaxed);
                return Err(Fault::Final(AiError::stopped()));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn pause(long: Duration, stop: &AtomicBool) -> Result<(), AiError> {
    let end = Instant::now() + long;
    while Instant::now() < end {
        if stop.load(Ordering::Relaxed) {
            return Err(AiError::stopped());
        }
        std::thread::sleep(LOOK_UP.min(end.saturating_duration_since(Instant::now())));
    }
    Ok(())
}

pub fn send(
    c: &Claude,
    body: &Value,
    stop: &AtomicBool,
    tell: &dyn Fn(&str),
) -> Result<Answer, AiError> {
    let body = Arc::new(body.to_string());
    let mut wait = c.pace;
    for tried in 1.. {
        match once(c, &body, stop) {
            Ok(answer) => return Ok(answer),
            Err(Fault::Final(e)) => return Err(e),
            Err(Fault::Again(_, e)) if tried == TRIES => return Err(e),
            Err(Fault::Again(said, _)) => {
                if tried > 1 {
                    tell("Waiting for Claude");
                }
                pause(said.unwrap_or(wait).min(LONGEST_PAUSE), stop)?;
                wait = (wait * 2).min(c.pace * 16);
            }
        }
    }
    Err(AiError::busy())
}
