# src-tauri/src/consent/commands.rs

The questions for the window of TCursor.

## asks_waiting

```rust
pub fn asks_waiting() -> Vec<Ask>
```

The open questions.

## asks_answer

```rust
pub fn asks_answer(id: String, yes: bool) -> Result<(), String>
```

The person's answer to one of them.
