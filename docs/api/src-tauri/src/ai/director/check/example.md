# src-tauri/src/ai/director/check/example.rs

A ready-made infographic, chart or number comes with true rows and a headline about them. When the rows are new and the headline is still the old one, the film says something false.

## SAYS_SO

The word in the source line of every ready-made graphic that has rows of its own to be replaced.

## FEW

Texts of up to this many words are not looked at: they fit many rows.

## left

```rust
pub fn left(doc: &EditDoc) -> Vec<String>
```

One line for each graphic with sentences of its example still in it. It names the parts and what they say.
