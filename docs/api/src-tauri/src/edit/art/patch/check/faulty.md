# src-tauri/src/edit/art/patch/check/faulty.rs

Words for a drawing that could not be read at all.

## EASES

The eases, as the message lists them.

The beats of a drawing are named in the same way, as `beats.sort`.

## faulty

```rust
pub fn faulty(all: &Value, e: serde_json::Error) -> String
```

Names the first part and key that cannot be read, such as `bar.eye.turn`, with what may stand there. A faulty row of a table is named by its place, such as `data.rows[2]`, and shown by example. When neither is found, the reader's own message is returned.
