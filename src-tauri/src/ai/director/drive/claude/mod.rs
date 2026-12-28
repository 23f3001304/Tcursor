use super::{Driver, Job};
use crate::ai::director::prompt;
use crate::ai::director::tools::{self, Reply, TOOLS};
use crate::ai::error::AiError;
use crate::export::preview::base64_encode;
use crate::ports::secrets::Secret;
use serde_json::{json, Value};
use std::time::Duration;
use stream::Answer;

mod send;
mod stream;

const HOST: &str = "https://api.anthropic.com";
const PACE: Duration = Duration::from_millis(500);
const ANSWER_TOKENS: u32 = 32_000;
const MOST_TURNS: usize = 40;
// New tokens of one run, those from the cache not counted. Near the end the model is told to
// finish; at the end the steps it has made are what the user gets.
const MOST_TOKENS: u64 = 300_000;
const WRAP_UP_AT: u64 = 240_000;
const WRAP_UP_TURNS: usize = 5;

pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub say: &'static str,
}

// The first one is what everybody starts with.
pub const MODELS: [Model; 3] = [
    Model {
        id: "claude-opus-5-6",
        name: "Opus 5.6",
        say: "The best eye. Costs the most.",
    },
    Model {
        id: "claude-sonnet-5-6",
        name: "Sonnet 5.6",
        say: "Quick and good, for about half.",
    },
    Model {
        id: "claude-haiku-5-5",
        name: "Haiku 5.5",
        say: "The cheapest, for tidying up.",
    },
];

// The Claude API with the user's own key.
#[derive(Clone)]
pub struct Claude {
    host: String,
    key: Secret,
    model: String,
    pace: Duration,
}

fn said(role: &str, content: impl Into<Value>) -> Value {
    json!({"role": role, "content": content.into()})
}

fn words(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn result(id: &Value, reply: Reply) -> Value {
    let mut content = vec![words(&reply.text)];
    content.extend(reply.pictures.iter().map(|jpg| {
        let data = base64_encode(jpg);
        json!({"type": "image", "source": {
            "type": "base64", "media_type": "image/jpeg", "data": data,
        }})
    }));
    json!({
        "type": "tool_result", "tool_use_id": id, "content": content, "is_error": reply.error,
    })
}

// INVARIANT: when a second model took over in the middle, what the first one had begun does not
// count: its tool calls are not run, and they and its thinking are not sent back.
fn counted(blocks: Vec<Value>) -> Vec<Value> {
    let over = blocks.iter().rposition(|b| b["type"] == "fallback");
    let kept = |(i, b): &(usize, Value)| {
        over.is_none_or(|at| *i >= at) || matches!(b["type"].as_str(), Some("text" | "fallback"))
    };
    let all = blocks.into_iter().enumerate().filter(kept);
    all.map(|(_, b)| b).collect()
}

fn spoken(blocks: &[Value]) -> String {
    let texts = blocks.iter().filter(|b| b["type"] == "text");
    let texts: Vec<&str> = texts.filter_map(|b| b["text"].as_str()).collect();
    texts.join("\n").trim().to_string()
}

impl Claude {
    pub fn new(key: Secret, model: &str) -> Self {
        Self {
            host: HOST.into(),
            key,
            model: model.into(),
            pace: PACE,
        }
    }

    // The smallest model has no second one to take over when it declines.
    fn falls_back(&self) -> bool {
        !self.model.starts_with("claude-haiku")
    }

    fn body(&self, talk: &[Value]) -> Value {
        let tools: Vec<Value> = TOOLS
            .iter()
            .map(|t| json!({"name": t.name, "description": t.say(), "input_schema": t.schema()}))
            .collect();
        let mut body = json!({
            "model": self.model,
            "max_tokens": ANSWER_TOKENS,
            "stream": true,
            "output_config": {"effort": "medium"},
            "cache_control": {"type": "ephemeral"},
            "system": [{
                "type": "text", "text": prompt::guide(), "cache_control": {"type": "ephemeral"},
            }],
            "tools": tools,
            "messages": talk,
        });
        if self.falls_back() {
            body["fallbacks"] = "default".into();
        }
        body
    }

    // Runs the tools the model asked for. All results go back in one message.
    fn work(&self, job: &mut Job, blocks: &[Value]) -> Result<Vec<Value>, AiError> {
        let mut results = Vec::new();
        for call in blocks.iter().filter(|b| b["type"] == "tool_use") {
            if job.stopped() {
                return Err(AiError::stopped());
            }
            let name = call["name"].as_str().unwrap_or_default();
            let reply = match tools::tool(name) {
                Some(t) => {
                    (job.tell)(&t.doing(&call["input"]));
                    tools::run(t, job.ws, &call["input"])
                }
                None => Reply::error(format!("There is no tool \"{name}\"")),
            };
            results.push(result(&call["id"], reply));
        }
        Ok(results)
    }
}

impl Driver for Claude {
    fn direct(&self, job: &mut Job) -> Result<(), AiError> {
        let mut talk = vec![said("user", prompt::opening(job.ask))];
        let mut spent = 0;
        for turn in 1..=MOST_TURNS {
            let Answer {
                blocks,
                stop,
                fresh,
            } = send::send(self, &self.body(&talk), job.stop, job.tell)?;
            spent += fresh;
            match stop.as_str() {
                "tool_use" => {
                    let blocks = counted(blocks);
                    let mut results = self.work(job, &blocks)?;
                    if job.ws.done.is_some() || spent > MOST_TOKENS {
                        return Ok(());
                    }
                    if spent > WRAP_UP_AT || turn + WRAP_UP_TURNS > MOST_TURNS {
                        results.push(words(prompt::WRAP_UP));
                    }
                    talk.push(said("assistant", blocks));
                    talk.push(said("user", results));
                }
                "pause_turn" => talk.push(said("assistant", counted(blocks))),
                "refusal" => return Err(AiError::declined()),
                "end_turn" | "stop_sequence" => {
                    job.ws.done = Some(spoken(&blocks)).filter(|s| !s.is_empty());
                    return Ok(());
                }
                _ => return Err(AiError::unreadable()),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "fake_server.rs"]
pub(crate) mod fake_server;
#[cfg(test)]
#[path = "claude_tests.rs"]
mod tests;
