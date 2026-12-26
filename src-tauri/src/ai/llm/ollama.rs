use crate::ai::error::AiError;
use crate::ai::llm::budget::ANSWER_TOKENS;
use crate::ai::llm::node::Node;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const HOST: &str = "http://localhost:11434";
const KEEP_ALIVE: &str = "10m";
const TEMPERATURE: f32 = 0.1;

#[derive(Serialize)]
struct Msg<'a> {
    role: &'a str,
    content: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    images: Option<&'a [String]>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Format<'a> {
    Shape(&'a Node),
    Any(&'a str),
}

#[derive(Serialize)]
struct Options {
    num_ctx: u32,
    num_predict: u32,
    temperature: f32,
}

#[derive(Serialize)]
struct ChatReq<'a> {
    model: &'a str,
    messages: [Msg<'a>; 2],
    stream: bool,
    format: Format<'a>,
    keep_alive: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    think: Option<bool>,
    options: Options,
}

#[derive(Serialize)]
pub struct OllamaModel {
    pub name: String,
    pub vision: bool,
}

#[derive(Deserialize)]
struct RespMsg {
    content: String,
}

#[derive(Deserialize)]
struct ChatResp {
    message: RespMsg,
}

#[derive(Deserialize)]
struct ErrResp {
    error: String,
}

#[derive(Deserialize)]
struct TagsResp {
    models: Vec<TagEntry>,
}
#[derive(Deserialize)]
struct TagEntry {
    name: String,
}

pub struct Turn<'a> {
    pub model: &'a str,
    pub system: &'a str,
    pub user: &'a str,
    pub images: &'a [String],
    pub shape: &'a Node,
    pub window: u32,
    pub thinks: bool,
}

pub fn list_models() -> Result<Vec<String>, AiError> {
    list_at(HOST)
}

fn list_at(host: &str) -> Result<Vec<String>, AiError> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(2))
        .timeout_read(Duration::from_secs(10))
        .build();
    let tags: TagsResp = agent
        .get(&format!("{host}/api/tags"))
        .call()
        .map_err(|_| AiError::offline())?
        .into_json()
        .map_err(|_| AiError::offline())?;
    let mut names: Vec<String> = tags
        .models
        .into_iter()
        .map(|m| m.name)
        .filter(|n| !n.to_lowercase().contains("embed"))
        .collect();
    names.sort_by_key(|n| (special_purpose(n), n.contains('/')));
    Ok(names)
}

pub(crate) fn special_purpose(name: &str) -> bool {
    let name = name.to_lowercase();
    [
        "caption", "ocr", "translat", "-mt", "guard", "math", "rerank",
    ]
    .iter()
    .any(|w| name.contains(w))
}

fn body<'a>(turn: &Turn<'a>, format: Format<'a>) -> ChatReq<'a> {
    ChatReq {
        model: turn.model,
        messages: [
            Msg {
                role: "system",
                content: turn.system,
                images: None,
            },
            Msg {
                role: "user",
                content: turn.user,
                images: (!turn.images.is_empty()).then_some(turn.images),
            },
        ],
        stream: false,
        format,
        keep_alive: KEEP_ALIVE,
        think: turn.thinks.then_some(false),
        options: Options {
            num_ctx: turn.window,
            num_predict: ANSWER_TOKENS,
            temperature: TEMPERATURE,
        },
    }
}

pub fn chat(turn: &Turn) -> Result<String, AiError> {
    let secs = if turn.images.is_empty() { 300 } else { 600 };
    chat_at(HOST, turn, Duration::from_secs(secs))
}

fn chat_at(host: &str, turn: &Turn, patience: Duration) -> Result<String, AiError> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(patience)
        .build();
    let send = |format: Format| {
        agent
            .post(&format!("{host}/api/chat"))
            .send_json(body(turn, format))
    };
    let answer = match send(Format::Shape(turn.shape)) {
        Err(ureq::Error::Status(code, r)) if code != 404 => {
            let said = r.into_json::<ErrResp>().map(|e| e.error);
            let said = said.unwrap_or_default().to_lowercase();
            let about_shape = ["schema", "format", "grammar"]
                .iter()
                .any(|w| said.contains(w));
            if !about_shape {
                return Err(refused(code, &said));
            }
            send(Format::Any("json"))
        }
        other => other,
    };
    let reply = answer.map_err(|e| match e {
        ureq::Error::Status(404, _) => AiError::model_missing(turn.model),
        ureq::Error::Status(code, r) => {
            let said = r.into_json::<ErrResp>().map(|e| e.error);
            refused(code, &said.unwrap_or_default().to_lowercase())
        }
        ureq::Error::Transport(t) => match t.kind() {
            ureq::ErrorKind::Io => AiError::timed_out(),
            _ => AiError::offline(),
        },
    })?;
    let parsed: ChatResp = reply.into_json().map_err(|e| match e.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => AiError::timed_out(),
        _ => AiError::unreadable(),
    })?;
    Ok(parsed.message.content)
}

fn refused(code: u16, said: &str) -> AiError {
    if said.contains("memory") {
        AiError::out_of_memory()
    } else {
        AiError::refused(code)
    }
}

#[cfg(test)]
#[path = "ollama_tests.rs"]
mod tests;
