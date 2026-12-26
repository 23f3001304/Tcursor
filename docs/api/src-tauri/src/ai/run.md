# src-tauri/src/ai/run.rs

The propose pass end to end: load the recording, look at it, ask the model, check what comes back. Everything blocking lives here so `ai::commands` stays a thin `spawn_blocking` wrapper.

One clock runs through the whole pass, the document's own. `Take` moves every raw time onto it once, so the transcript, the picture times, the click points and the fallback reasons cannot disagree about when something happened.

## propose

```rust
pub fn propose(paths: &ProjectPaths, model: Option<String>, ask: Option<AiAsk>) -> Result<AiRun, AiError>
```

### Inputs

- `paths` - the project folder.
- `model` - the user's picked engine, or `None` to let `pick_model` choose an installed one.
- `ask` - what the user typed. One without words counts as none.

### Returns

`Ok(AiRun)` even when the model proposed nothing: an empty list is an answer, and `note` says why when the model did. `Err` only for things the user can act on.

### Implementation

1. `list_models` and `pick_model`, before anything is loaded, so "there is no AI here" is known at once. Then `vision::abilities` of the chosen one.
2. `Take::load`, and `Items::of` with what the user has picked.
3. With vision: `look_at`, then `jpegs_at`, then base64. Without: no pictures at all, and the prompt says so.
4. `think` with `ollama::chat` as the one that answers.
5. `frames: images.len()` - what was actually sent, NOT what was planned. A frame that failed to extract was never seen, and the sheet header must not claim it.

### Behaviors

- A proxy that cannot be built yields no frames rather than an error, and the run continues text-only.

## think

```rust
pub(crate) fn think(take, items, clicks, ask, seen_at, answer) -> Result<Plan, AiError>
```

The part between the recording and the proposals: `brief`, whatever `answer` says to it, `read_plan`, and `narrate::why_for` for any proposal without a reason. *Why the model is an argument:* the real-model runs in `live_tests.rs` go through exactly this code with a recording built by hand.

An answer without a plan in it is `AiError::unreadable`. It used to be an empty list, which read as "nothing to improve".

## look_at

```rust
fn look_at(take: &Take, items: &Items, clicks: &[ClickAt], ask: Option<&AiAsk>) -> Vec<FrameAt>
```

Which moments to send pictures of. With an ask, the playhead and the middle of every picked item come first and `ASKED_FRAMES` is the limit, since the user is waiting for an answer about one thing. Without one, the recording's own events up to `MAX_FRAMES`.
