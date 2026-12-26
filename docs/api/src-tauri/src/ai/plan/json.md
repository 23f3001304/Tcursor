# src-tauri/src/ai/plan/json.rs

Finding the JSON object inside whatever a model actually replied with. Needed even though the request carries a schema: an older server falls back to plain JSON mode, and an answer can run out of room.

## extract_json

```rust
pub fn extract_json(raw: &str) -> Option<String>
```

### Returns

One balanced `{...}`, or `None` when there is none to be had. An object that was cut off is closed after the last complete item in it, so the edits the model did finish are kept.

### Implementation

1. Strip a markdown fence if there is one: from the first ``` to the end of that line, up to the next ``` (or the end). *Why bother when the request sets `format: "json"`:* that option constrains the reply to be VALID JSON, not to be nothing but JSON, and a model that has been told to explain itself will happily fence its answer.
2. Balance-count braces from the first `{`, STRING-AWARE. A `{` or `}` inside a string value is not structure and must not move the depth counter. The scanner tracks whether it is inside a string, toggling on an unescaped `"` and skipping the character right after a `\` so an escaped quote cannot end the string early.
3. If the depth never returns to zero, everything up to the last `}` that closed an item of the list, with `]}` added. `None` when no item was finished.

### Behaviors

- `{"why":"the idle stretch } at the start", ...}` returns the WHOLE object. Without string-awareness the brace inside the reason would be taken for the closing one and the plan would be truncated to nothing.
- The mirror case, an unmatched `{` inside a string, must not imbalance the depth either: without string-awareness it would never return to zero and a perfectly valid reply would be reported as no JSON at all.
- An unterminated object without a finished item (`{"edits":[`) is `None`.
