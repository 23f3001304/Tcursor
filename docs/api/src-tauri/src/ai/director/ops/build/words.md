# src-tauri/src/ai/director/ops/build/words.rs

Captions, and changes to older text blocks. New texts are made in `own.md`.

## shape

An `update_text` with the fields that were given.

## text_change

Changes a text. The second line stays when it is not mentioned.

## caption

A new caption.

## captions

```rust
pub fn captions(f: &Facts) -> Ops
```

Captions from what was said for the film. Without a narration it is refused.

## caption_change

Changes one.
