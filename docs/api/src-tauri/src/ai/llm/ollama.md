# src-tauri/src/ai/llm/ollama.rs

Thin synchronous HTTP client for a local Ollama: `chat` posts one turn and returns the model's answer as text, `list_models` says which chat models are installed. This and `vision.rs` are the only files of the AI that make network calls, and both only to this computer. The long read timeouts are deliberate: a local model on a laptop is slow, and cutting it short would report a timeout for work that was about to succeed.

## HOST

`http://localhost:11434`. Tests pass their own host to `chat_at` and `list_at`.

## OllamaModel

```rust
pub struct OllamaModel { pub name: String, pub vision: bool }
```

One installed model as the engine picker sees it. `vision` comes from `llm::vision::has_vision`, not from the name.

## list_models

```rust
pub fn list_models() -> Result<Vec<String>, AiError>
```

The installed chat models, via `GET /api/tags`. `AiError::offline` when nobody answers; an empty list when Ollama runs without a chat model. The two need different words.

### Implementation

A 2s connect timeout, much shorter than a chat's, because this decides how fast the AI panel can be used. Embedding models are dropped, since they cannot chat. The first name is the default when the user picked none, so models made for one narrow job (`special_purpose`) go last, and before them names with a `/`, which come from a person rather than from the library.

### Used by

- `src-tauri/src/ai/commands.rs` (`list_ollama_models`) - each name paired with `has_vision` for the engine picker.
- `src-tauri/src/ai/run.rs` (`propose`) - the list `pick_model` checks the user's choice against.

## list_at

`list_models` against any host.

## special_purpose

Whether a name says the model captions, reads, translates, guards, reranks or does sums. Such a model answers an edit request with nonsense, and it used to be the default when it happened to be the newest one installed.

## Turn

```rust
pub struct Turn<'a> { pub model, pub system, pub user, pub images, pub shape: &'a Node, pub window: u32, pub thinks: bool }
```

One request. `images` are base64 without a data-URL prefix. `thinks` is whether the model has a thinking mode.

## chat

```rust
pub fn chat(turn: &Turn) -> Result<String, AiError>
```

One turn with a read timeout of 300s, or 600s with pictures. Loading a model onto a graphics card that is busy with something else has been seen to take 150s before the first word. Returns the raw answer; `plan::mapping` judges it.

## chat_at

```rust
fn chat_at(host: &str, turn: &Turn, patience: Duration) -> Result<String, AiError>
```

### Implementation

Sends the schema as `format`. A server that refuses it with words about a schema, a format or a grammar is asked once more with `format: "json"`, which every version knows; the answer is then only as good as the prompt, and `plan::json` and `plan::mapping` take it from there. Any other refusal is not retried.

Then the failures in plain words: a 404 is a model that is gone, an error about memory is its own message, an unanswered connection is `offline`, and a read that ran out of time is `timed_out`.

## body

```rust
fn body<'a>(turn: &Turn<'a>, format: Format<'a>) -> ChatReq<'a>
```

The request body, apart from the call so what goes on the wire can be tested.

### Behaviors

- `images` belongs to the USER MESSAGE, not to the request and not to the system message (A8). Ollama ignores it anywhere else, which would look exactly like a model that cannot see. Without pictures the key is absent.
- `think: false` is sent only to a model that can think. Others refuse the key, and one left thinking spent the whole length of its answer on it.

## refused

An error status as an `AiError`, telling "too little memory" apart from the rest.

## Msg

One chat message. `images` is skipped when `None`.

## Format

The `format` field: a schema, or the word `json`.

## Options

`num_ctx`, `num_predict` and `temperature`. The window has to be asked for: the server's default is small, and what does not fit is dropped without an error.

## ChatReq

The `/api/chat` request body.

## KEEP_ALIVE

`10m`. The model stays loaded between two requests, so the second one does not wait for it.

## TEMPERATURE

0.1. Editing is not a place for surprises.
