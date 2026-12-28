# src-tauri/src/make/voice/times/heard.rs

Finding the words with what speech recognition heard.

## matched

```rust
pub fn matched(words: &[Token], heard: &[CaptionWord]) -> Vec<Option<u32>>
```

The words both have in common, in the same order, keep the times that were heard. What was heard wrong is only a gap.
