# src-tauri/src/ai/director/prompt/how/mod.rs

What the director looks up only when it writes its own text, effect or graphic, so that other runs do not pay for it. The words are in the `.md` files beside this one; tests check their examples work and every function and name is explained.

## TOPICS

The sixteen topics.

- How a film is thought out: `films` (what makes a film its own, how one thing turns into the next), `explainers`, `essays`, `shots` (what a video from a recording is built of).
- Texts and effects: `text`, `movement`, `marks`, `texture`, `effects`, `formulas`.
- Graphics: `graphics`, `charts`, `drawing`, `letters` (words that are typed or come one by one), `space`, `scenes` (film without the recording, the camera over a sheet, the recording inside a graphic).

## part

```rust
pub fn part(about: &str) -> Option<&'static str>
```

The guide for a topic, or `None`.
