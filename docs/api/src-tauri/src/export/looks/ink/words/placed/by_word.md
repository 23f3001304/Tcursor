# src-tauri/src/export/looks/ink/words/placed/by_word.rs

`word-by-word`: every word arrives on its own.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Words rise out of their line, land on the page or drop onto it. All shadows are drawn before all words. Long texts come faster, so that everything has arrived before the end. The last word in reading order gets the colour, wherever it stands.
