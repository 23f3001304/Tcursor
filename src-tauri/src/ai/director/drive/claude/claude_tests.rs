use super::fake_server::{call, events, Fake, Say};
use super::*;
use crate::ai::director::draft::plan::Plan;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::fixture::workspace;
use crate::ai::error::AiErrorKind;
use crate::ai::plan::schema::AiAsk;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

fn claude(host: &str, model: &str) -> Claude {
    Claude {
        host: host.into(),
        key: Secret::new("test-key").unwrap(),
        model: model.into(),
        pace: Duration::from_millis(5),
    }
}

struct Ran {
    plan: Plan,
    ended: Result<(), AiError>,
    told: Vec<String>,
    fake: Fake,
}

fn run_with(model: &str, answers: Vec<Say>) -> Ran {
    let fake = Fake::new(answers);
    let (mut ws, _): (Workspace, _) = workspace();
    let ask = AiAsk {
        text: "Make a launch video".into(),
        ..Default::default()
    };
    let told = Mutex::new(Vec::new());
    let ended = claude(&fake.host, model).direct(&mut Job {
        ask: &ask,
        ws: &mut ws,
        tell: &|line| told.lock().unwrap().push(line.to_string()),
        stop: &AtomicBool::new(false),
    });
    Ran {
        plan: ws.plan(),
        ended,
        told: told.into_inner().unwrap(),
        fake,
    }
}

fn run(answers: Vec<Say>) -> Ran {
    run_with(MODELS[0].id, answers)
}

fn finish() -> Say {
    let call = call("t9", "finish", json!({"summary": "Done."}));
    Say::Stream(events("tool_use", &[call]))
}

fn zoom(id: &str, from: u32) -> Value {
    let op = json!({"do": "zoom", "from": from, "to": from + 3, "scale": 2, "follow": true});
    call(
        id,
        "apply",
        json!({"why": "Closer to the click", "ops": [op]}),
    )
}

#[test]
fn it_looks_edits_and_finishes_and_sends_everything_back_as_it_came() {
    let thought = json!({"type": "thinking", "thinking": "", "signature": "abc"});
    let ran = run(vec![
        Say::Stream(events(
            "tool_use",
            &[
                thought.clone(),
                call("t1", "look_at_recording", json!({})),
                call("t2", "see", json!({"moments": [1, 5]})),
            ],
        )),
        Say::Stream(events("tool_use", &[zoom("t3", 4)])),
        finish(),
    ]);
    assert_eq!(ran.ended, Ok(()));
    assert_eq!((ran.plan.steps.len(), ran.plan.note.as_str()), (1, "Done."));
    assert_eq!(
        ran.told[1..],
        ["Watching the recording", "Closer to the click", "Finishing"]
    );
    let asked = ran.fake.asked();
    let last = asked[2].body["messages"].as_array().unwrap();
    assert_eq!(
        last.len(),
        5,
        "one more exchange each time, nothing changed"
    );
    assert_eq!(last[..3], asked[1].body["messages"].as_array().unwrap()[..]);
    assert_eq!(last[1]["content"][0], thought);
    assert_eq!(last[1]["content"][2]["input"], json!({"moments": [1, 5]}));
    let results = last[2]["content"].as_array().unwrap();
    assert_eq!(results.len(), 2, "all results in one message");
    assert_eq!(results[1]["tool_use_id"], "t2");
    assert_eq!(
        results[1]["content"][1]["source"]["media_type"],
        "image/jpeg"
    );
}

#[test]
fn the_request_is_what_the_service_expects() {
    let ran = run(vec![finish()]);
    let asked = &ran.fake.asked()[0];
    for line in [
        "post /v1/messages",
        "x-api-key: test-key",
        "anthropic-version: 2026-10-21",
        "anthropic-beta: server-side-fallback-2026-07-01",
    ] {
        assert!(asked.head.contains(line), "{line} not in {}", asked.head);
    }
    let b = &asked.body;
    assert_eq!(
        (&b["stream"], &b["fallbacks"]),
        (&true.into(), &"default".into())
    );
    assert_eq!(b["system"][0]["cache_control"]["type"], "ephemeral");
    assert_eq!(b["tools"].as_array().unwrap().len(), TOOLS.len());
    for gone in ["thinking", "temperature", "tool_choice"] {
        assert!(b.get(gone).is_none(), "{gone}");
    }
    let small = run_with(MODELS[2].id, vec![finish()]);
    let asked = &small.fake.asked()[0];
    assert!(asked.body.get("fallbacks").is_none() && !asked.head.contains("anthropic-beta"));
}

fn error(kind: &str, message: &str) -> Value {
    json!({"type": "error", "error": {"type": kind, "message": message}})
}

#[test]
fn a_busy_service_is_asked_again() {
    let ran = run(vec![
        Say::Json(529, "", error("overloaded_error", "Overloaded")),
        Say::Json(
            429,
            "retry-after: 0\r\n",
            error("rate_limit_error", "Slow down"),
        ),
        Say::Stream(vec![error("overloaded_error", "Overloaded")]),
        Say::Stream(events("tool_use", &[zoom("t1", 4)])[..5].to_vec()),
        finish(),
    ]);
    assert_eq!(ran.ended, Ok(()));
    assert_eq!(ran.fake.asked().len(), 5);
    assert!(ran.plan.steps.is_empty(), "half an answer runs no tool");
    assert!(ran.told.contains(&"Waiting for Claude".to_string()));
}

#[test]
fn what_waiting_cannot_mend_is_said_at_once_in_plain_words() {
    let spent = json!({"error": {"type": "rate_limit_error", "message": "x",
        "details": {"error_code": "enforced_spend_limit_reached"}}});
    let low = error("invalid_request_error", "Your credit balance is too low.");
    for (say, kind, words) in [
        (
            Say::Json(401, "", error("authentication_error", "x")),
            AiErrorKind::Key,
            "did not accept the key",
        ),
        (
            Say::Json(403, "", error("permission_error", "x")),
            AiErrorKind::Key,
            "may not use that model",
        ),
        (
            Say::Json(402, "", error("billing_error", "x")),
            AiErrorKind::Credit,
            "no credit",
        ),
        (
            Say::Json(429, "retry-after: 900\r\n", spent),
            AiErrorKind::Credit,
            "spending limit",
        ),
        (
            Say::Json(400, "", low),
            AiErrorKind::Failed,
            "credit balance is too low",
        ),
        (
            Say::Json(503, "x-should-retry: false\r\n", json!({})),
            AiErrorKind::Failed,
            "very busy",
        ),
        (
            Say::Stream(events("refusal", &[zoom("t1", 4)])),
            AiErrorKind::Failed,
            "did not want",
        ),
        (
            Say::Stream(events("max_tokens", &[zoom("t1", 4)])),
            AiErrorKind::Failed,
            "could not be used",
        ),
    ] {
        let ran = run(vec![say]);
        let e = ran.ended.unwrap_err();
        assert_eq!(e.kind, kind, "{}", e.message);
        assert!(e.message.contains(words), "{} has no {words}", e.message);
        assert!(!e.message.contains("test-key"));
        assert!(ran.plan.steps.is_empty(), "no tool of a broken answer ran");
    }
}

#[test]
fn nobody_there_is_told_as_offline() {
    let (mut ws, _) = workspace();
    let ended = claude("http://127.0.0.1:1", MODELS[0].id).direct(&mut Job {
        ask: &AiAsk::default(),
        ws: &mut ws,
        tell: &|_| {},
        stop: &AtomicBool::new(false),
    });
    assert_eq!(ended.unwrap_err().kind, AiErrorKind::Unreached);
}

#[test]
fn stop_works_while_the_model_is_still_thinking() {
    let fake = Fake::new(vec![
        Say::Stream(events("tool_use", &[zoom("t1", 4)])),
        Say::Hang(vec![json!({"type": "ping"})]),
    ]);
    let (mut ws, _) = workspace();
    let stop = AtomicBool::new(false);
    let began = Instant::now();
    let ended = std::thread::scope(|s| {
        s.spawn(|| {
            while fake.asked().len() < 2 {
                std::thread::sleep(Duration::from_millis(5));
            }
            stop.store(true, Ordering::Relaxed);
        });
        claude(&fake.host, MODELS[0].id).direct(&mut Job {
            ask: &AiAsk::default(),
            ws: &mut ws,
            tell: &|_| {},
            stop: &stop,
        })
    });
    assert_eq!(ended.unwrap_err().kind, AiErrorKind::Stopped);
    assert!(began.elapsed() < Duration::from_secs(5));
    assert_eq!(ws.plan().steps.len(), 1, "what was ready stays");
}

#[test]
fn what_a_model_began_before_another_took_over_does_not_count() {
    let over = json!({"type": "fallback"});
    let ran = run(vec![
        Say::Stream(events(
            "tool_use",
            &[
                json!({"type": "thinking", "thinking": "", "signature": "old"}),
                json!({"type": "text", "text": "Let me see"}),
                zoom("t1", 4),
                over.clone(),
                zoom("t2", 11),
            ],
        )),
        finish(),
    ]);
    assert_eq!(ran.plan.steps.len(), 1);
    assert_eq!(ran.plan.steps[0].at_ms, 11_000);
    let talk = &ran.fake.asked()[1].body["messages"];
    let kinds: Vec<&str> = talk[1]["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["type"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["text", "fallback", "tool_use"]);
    assert_eq!(talk[2]["content"].as_array().unwrap().len(), 1);
}

#[test]
fn a_model_that_only_talks_leaves_its_words_and_an_unknown_tool_is_answered() {
    let words = json!({"type": "text", "text": "Which of the two boards do you mean?"});
    let ran = run(vec![
        Say::Stream(events("tool_use", &[call("t1", "sing", json!({}))])),
        Say::Stream(events("end_turn", &[words])),
    ]);
    assert_eq!(ran.plan.note, "Which of the two boards do you mean?");
    let results = &ran.fake.asked()[1].body["messages"][2]["content"];
    assert_eq!(results[0]["is_error"], true);
}
