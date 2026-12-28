# src-tauri/src/ai/director/prompt/how/mod.rs

What the director looks up only when it writes its own text, effect, graphic or sound, so that other runs do not pay for it. The words are in the `.md` files beside this one; tests check their examples work and every function and name is explained.

## TOPICS

The twenty-eight topics.

- `story`: what happens in a film before there is a picture: who wants what, what is in the way, where it turns.
- How a film is thought out: `films` (what makes a film its own, how one thing turns into the next), `explainers`, `essays`, `shots` (what a video from a recording is built of).
- How a picture gets good: `craft` (what is built out of what, one set of assets, light, depth, detail, round movement).
- Texts and effects: `text`, `movement`, `marks`, `texture`, `effects`, `cuts` (which of the change-overs out of rectangles and letters for what), `formulas`.
- `styles`: the looks that make the picture out of something else (dots, signs, print, screens, drawing, materials, colour, time, light) and the flash cuts.
- `objects`: effects, words and graphics for one thing alone, or for all but it.
- `infographics`: data that proves a sentence and then turns into a second picture: tables, beats, marks that travel.
- Graphics: `graphics`, `charts`, `drawing`, `letters` (words that are typed or come one by one), `space`, `world` (a story in a room: bodies cut open, labels that hold on, streams, an eye that goes from place to place), `scenes` (film without the recording, the camera over a sheet, the recording inside a graphic).
- `voice`: how to write a narration, have it said, and set pictures to its words.
- `sound`: every sound effect and style of music.
- `assets`: making pictures and 3D models of its own.
- `rendered`: real things in real light, rendered in Blender with the kit of TCursor.
- `demos`: how a website is filmed, and how After Effects is worked.

## part

```rust
pub fn part(about: &str) -> Option<&'static str>
```

The guide for a topic, or `None`.
