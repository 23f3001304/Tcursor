# src-tauri/src/ai/director/check/scenes.rs

Whether every scene has something on it.

## GLIMPSE_MS

```rust
const GLIMPSE_MS: u32 = 250;
```

A shorter gap is a breath between two graphics.

## bare

```rust
fn bare(doc: &EditDoc, c: &Clip) -> Option<(u32, u32)>
```

The first stretch of a scene on which no text, graphic or effect stands. Effects for the whole video do not count.

## empty

```rust
pub fn empty(doc: &EditDoc) -> Vec<String>
```

One line for each scene with such a stretch, with the times its graphic should have.
