# src-tauri/src/ai/director/prompt/how/mod.rs

What the director looks up only when it writes its own text or effect, so that other runs do not pay for it. The words are in the `.md` files beside this one; tests check their examples work and every function and name is explained.

## TOPICS

The six topics: `text`, `movement`, `marks`, `texture`, `effects`, `formulas`.

## part

```rust
pub fn part(about: &str) -> Option<&'static str>
```

The guide for a topic, or `None`.
