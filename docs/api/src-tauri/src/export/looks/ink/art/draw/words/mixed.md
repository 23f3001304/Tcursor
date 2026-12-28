# src-tauri/src/export/looks/ink/art/draw/words/mixed.rs

Texts in which words in stars have letters of their own.

## laid

```rust
pub fn laid(line: &Line, face: Face, star: &Star, k: f32) -> Laid
```

Sets the words with the free text's own layout (`export/looks/ink/free/set/mod.md`), where every kind of letters stands on one ground. What is too high is set again a little smaller. An italic among heavy letters has weight 400 unless `star.weight` says something else.
