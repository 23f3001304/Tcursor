use super::send::{fault, Fault};
use crate::ai::error::AiError;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::io::BufRead;
use std::sync::atomic::{AtomicBool, Ordering};

// One whole answer of the model, put together again from its stream.
#[derive(Debug, Default, PartialEq)]
pub struct Answer {
    pub blocks: Vec<Value>,
    pub stop: String,
    // Tokens that were not served from the cache: what a turn really costs.
    pub fresh: u64,
}

#[derive(Default)]
struct Parts {
    open: BTreeMap<u64, (Value, String)>,
    answer: Answer,
    put_in: u64,
    put_out: u64,
}

fn grow(block: &mut Value, key: &str, more: &Value) {
    let text = block[key].as_str().unwrap_or_default().to_string();
    block[key] = (text + more.as_str().unwrap_or_default()).into();
}

impl Parts {
    fn broken() -> Fault {
        Fault::Again(None, AiError::no_answer())
    }

    fn usage(&mut self, u: &Value) {
        let of = |key: &str| u[key].as_u64().unwrap_or(0);
        let put_in = of("input_tokens") + of("cache_creation_input_tokens");
        self.put_in = self.put_in.max(put_in);
        self.put_out = self.put_out.max(of("output_tokens"));
    }

    // INVARIANT: every block goes back to the model exactly as it came, thinking and its signature
    // included: it refuses a conversation that was changed afterwards.
    fn delta(&mut self, at: u64, d: &Value) {
        let Some((block, input)) = self.open.get_mut(&at) else {
            return;
        };
        match d["type"].as_str().unwrap_or_default() {
            "text_delta" => grow(block, "text", &d["text"]),
            "thinking_delta" => grow(block, "thinking", &d["thinking"]),
            "signature_delta" => grow(block, "signature", &d["signature"]),
            "input_json_delta" => *input += d["partial_json"].as_str().unwrap_or_default(),
            _ => {}
        }
    }

    // `true` when the answer is complete.
    fn event(&mut self, e: &Value) -> Result<bool, Fault> {
        let at = e["index"].as_u64().unwrap_or(0);
        match e["type"].as_str().unwrap_or_default() {
            "message_start" => self.usage(&e["message"]["usage"]),
            "content_block_start" => {
                let block = e["content_block"].clone();
                self.open.insert(at, (block, String::new()));
            }
            "content_block_delta" => self.delta(at, &e["delta"]),
            "content_block_stop" => self.close(at),
            "message_delta" => {
                self.usage(&e["usage"]);
                if let Some(stop) = e["delta"]["stop_reason"].as_str() {
                    self.answer.stop = stop.to_string();
                }
            }
            "error" => return Err(fault(0, None, None, &e["error"])),
            "message_stop" => return Ok(true),
            _ => {}
        }
        Ok(false)
    }

    fn close(&mut self, at: u64) {
        let Some((mut block, input)) = self.open.remove(&at) else {
            return;
        };
        if block["type"] == "tool_use" && !input.trim().is_empty() {
            // Input that was cut off belongs to an answer that did not end with a tool call, and
            // such an answer runs no tool.
            block["input"] = serde_json::from_str(&input).unwrap_or(json!(Map::new()));
        }
        let empty = block["type"] == "text" && block["text"] == "";
        if !empty {
            self.answer.blocks.push(block);
        }
    }
}

pub fn read(from: impl BufRead, gone: &AtomicBool) -> Result<Answer, Fault> {
    let mut parts = Parts::default();
    for line in from.lines() {
        if gone.load(Ordering::Relaxed) {
            break;
        }
        let line = line.map_err(|_| Parts::broken())?;
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let event: Value = serde_json::from_str(data).map_err(|_| Parts::broken())?;
        if parts.event(&event)? {
            parts.answer.fresh = parts.put_in + parts.put_out;
            return Ok(parts.answer);
        }
    }
    Err(Parts::broken())
}
