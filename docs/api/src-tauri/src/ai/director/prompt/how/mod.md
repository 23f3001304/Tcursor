# src-tauri/src/ai/director/prompt/how/mod.rs

What the director looks up only when it writes its own text, effect, graphic or sound, so that other runs do not pay for it. The words are in the `.md` files beside this one; tests check their examples work and every function and name is explained.

## TOPICS

The twenty topics.

- How a film is thought out: `films` (what makes a film its own, how one thing turns into the next), `explainers`, `essays`, `shots` (what a video from a recording is built of).
- Texts and effects: `text`, `movement`, `marks`, `texture`, `effects`, `cuts` (which of the change-overs out of rectangles and letters for what), `formulas`.
- Graphics: `graphics`, `charts`, `drawing`, `letters` (words that are typed or come one by one), `space`, `scenes` (film without the recording, the camera over a sheet, the recording inside a graphic).
- `voice`: how to write a narration, have it said, and set pictures to its words.
- `sound`: every sound effect and style of music.
- `assets`: making pictures and 3D models of its own.

## part

```rust
pub fn part(about: &str) -> Option<&'static str>
```

The guide for a topic, or `None`.
