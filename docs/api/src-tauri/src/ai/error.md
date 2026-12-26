# src-tauri/src/ai/error.rs

What can go wrong when the AI is asked, in words for a person who has never heard of a server. Every message says what happened and what to do next, and carries a kind so the UI can tell "there is no AI on this computer" from "it was asked and it failed".

## AiErrorKind

```rust
pub enum AiErrorKind { Offline, NoModel, Failed }
```

On the wire `"offline"`, `"no_model"`, `"failed"`. The first two mean no AI is available: the Ask box offers what it can do by itself and does not show an error state. The third means a model was asked.

## AiError

```rust
pub struct AiError { pub kind: AiErrorKind, pub message: String }
```

The error type of `ai_propose`. Serialised as `{ kind, message }`; the TypeScript side turns it into the `AiError` class in `src/shared/aiRun.ts`.

### Behaviors

- `every_message_says_what_to_do_in_plain_words` - each message holds an instruction, and none of them says HTTP, localhost, JSON, serve or pull.

## AiError::offline

Nobody answers at Ollama's address. Kind `offline`.

## AiError::no_model

Ollama answers and has no chat model at all. Kind `no_model`.

## AiError::model_missing

The chosen model went away between listing and asking (a 404). Kind `no_model`, and the message names the model.

## AiError::timed_out

The read timeout ran out: the model is too slow for this request on this computer.

## AiError::out_of_memory

Ollama refused because the model does not fit in memory. Told apart from other refusals because the cure is different.

## AiError::unreadable

The reply had no plan in it, or the response was not one of Ollama's.

## AiError::refused

Any other status code. The number is kept in the message because it is the one thing a person can pass on when asking for help.

## AiError::recording

The event log of the project could not be read, so there are no clicks to go on.

## AiError::crashed

The worker thread died. Nothing a person can do except try again.
