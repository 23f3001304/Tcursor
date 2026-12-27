# src-tauri/src/export/looks/ink/words/loose/decode.rs

`decode`: signs flicker until the words are found.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Letters that are found stand still, the others change 22 times a second. A narrow letter gets a sign that is not much wider than itself. Letters that hang together are drawn as one as soon as all of them are found.
