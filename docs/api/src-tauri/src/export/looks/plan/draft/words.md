# src-tauri/src/export/looks/plan/draft/words.rs

The part of the draft that is about words on the finished picture.

## Draft::words

```rust
pub fn words(&mut self, looks: &[&Told])
```

Words stand on the finished picture. Only the first pass blurs and darkens it for all of them, and a written effect works on the words or on the picture with them on it.

## Draft::ground

```rust
fn ground(&mut self, mut u: U)
```

What a text does to the picture behind it, without its letters.
