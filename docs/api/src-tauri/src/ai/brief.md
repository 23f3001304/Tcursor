# src-tauri/src/ai/brief.rs

Everything one request to the model consists of, put together from the recording, the edit and what the user asked. Pure: the HTTP call is `ai::run`'s business.

## Brief

```rust
pub struct Brief { pub system: String, pub user: String, pub shape: Node, pub window: u32 }
```

- `system` - the instructions, from `llm::prompt`.
- `user` - the recording, the edit, the picture times and the request, in that order.
- `shape` - the JSON schema the answer has to follow, from the same `Offer` as the instructions.
- `window` - the `num_ctx` to ask for.

## brief

```rust
pub fn brief(take: &Take, items: &Items, ask: Option<&AiAsk>, seen_at: &[u32]) -> Brief
```

### Inputs

- `ask` - `None` to look over the whole recording.
- `seen_at` - when each picture that goes along was taken. Empty means the model sees nothing and is told so.

### Implementation

The instructions, the edit list and the request always go in whole. The recording gets the room that is left in the largest window (`budget::room`) and is thinned to it. The window is then chosen from what was really written, so a short clip does not pay for a large one.

### Behaviors

- The request is the last thing in the message, after the recording.
- The longest recording with pictures still fits `MAX_WINDOW`.

## request

```rust
fn request(ask: &AiAsk, dur_ms: u32, items: &Items) -> String
```

The playhead, the picked handles and the words of the request, cut to `ASK_MAX`. A playhead past the end is brought back to it.
