# src-tauri/src/ai/director/drive/claude/send.rs

One request: sent, tried again when that can help, and ended at once when the user wants to stop.

## API_VERSION

The version of the service this was written for.

## FALLBACK

The switch for letting another model take over.

## TRIES

How often a request is tried.

## LONGEST_PAUSE

No pause is longer, whatever the service says.

## CONNECT

How long to wait for a connection.

## SILENCE

How long the service may say nothing. It sends a sign of life every few seconds while the model thinks.

## LOOK_UP

How often Stop is looked at.

## Fault

`Final`, or `Again` with the pause the service asked for.

## status_of

The status that belongs to a kind of error. An error in the middle of an answer has none of its own.

## fault

```rust
pub fn fault(status: u16, wait: Option<Duration>, again: Option<bool>, error: &Value) -> Fault
```

What went wrong and whether to try again. It reads the status, the type and the code, never the words. A spending limit comes as a rate limit, and waiting for that one to pass would take until next month, so it counts as "no credit".

## refused

The same from an HTTP answer with its `retry-after` and `x-should-retry`.

## post

Sends the request and reads the answer. The only place that reveals the key.

## once

Runs `post` in a thread of its own and looks at Stop meanwhile, so that Stop works at once and not at the next word. The thread ends itself when it notices.

## pause

Waits, unless the user wants to stop.

## send

```rust
pub fn send(c: &Claude, body: &Value, stop: &AtomicBool, tell: &dyn Fn(&str)) -> Result<Answer, AiError>
```

Up to `TRIES` times with longer and longer pauses. From the second pause on the user reads that it waits for Claude.
