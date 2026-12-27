# src-tauri/src/export/looks/ink/words/loose/fly.rs

`fly-together`: loose letters fly in from everywhere and become words.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The letters start beyond the edge of the page, whatever its shape, and leave the same way. Letters that hang together fly as one.
