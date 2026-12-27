# src-tauri/src/export/looks/ink/letters/shape/emoji.rs

Which characters are emoji, and how long an emoji is.

## COLOURED

```rust
static COLOURED: [(u32, u32); 80] = ..;
```

The characters that are emoji in colour on their own (Unicode's `Emoji_Presentation`). Others, such as the heart ❤, only get their colours when the sign FE0F follows.

## coloured

```rust
pub fn coloured(c: char) -> bool
```

Whether a character is in that list.

## emoji

```rust
pub fn emoji(s: &str) -> Option<usize>
```

How many bytes at the start of a text are one emoji with all that belongs to it: skin tones, the box around a digit, and further emoji that a joiner ties to it. `None` when the text does not start with one.
