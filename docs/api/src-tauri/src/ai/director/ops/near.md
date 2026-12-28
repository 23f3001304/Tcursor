# src-tauri/src/ai/director/ops/near.rs

Names close to one that does not exist.

## near

```rust
pub fn near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Vec<&'a str>
```

Up to three names that look like a word that does not exist.

## or_near

```rust
pub fn or_near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> String
```

The same as the end of a sentence: ` Did you mean a or b?`, or nothing.
