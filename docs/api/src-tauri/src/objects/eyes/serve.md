# src-tauri/src/objects/eyes/serve.rs

The other end of the pipes.

## serve

```rust
pub fn serve(from: impl Read, to: impl Write, open: impl FnOnce(&Ask) -> Result<Box<dyn Eyes>, String>) -> std::io::Result<()>
```

Reads the question, loads the model, and answers one picture after the other until the input ends.
