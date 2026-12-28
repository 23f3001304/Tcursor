# src-tauri/src/make/voice/times/mod.rs

When each word of a sentence is said.

## LEAST_MS

```rust
const LEAST_MS: u32 = 40;
```

The shortest a word is shown for.

## marked

```rust
pub fn marked(words: &[Token], marks: &[(usize, u32)]) -> Vec<Option<u32>>
```

Where each word begins, from what a voice said about it.

## filled

```rust
pub fn filled(words: &[Token], known: &[Option<u32>], sound: &Levels) -> Vec<CaptionWord>
```

All words with their times. Where the beginning is not known the words share the sound by how long they are, and each ends where it is quiet before the next one.
