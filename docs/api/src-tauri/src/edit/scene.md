# src-tauri/src/edit/scene.rs

Scenes: stretches of film without a recording, for words and graphics on the ground of the video. A scene is an ordinary `Clip` whose time lies after the end of the recording (`src_in_ms >= clip_ms`), so everything that stands on it is placed on the same clock as on the recording, and its place in the film is its place in `clips`.

## is_scene

```rust
pub fn is_scene(&self, c: &Clip) -> bool
```

Whether a clip has no recording. Never true while the length of the recording is not known.

## only_scenes

```rust
pub fn only_scenes(&self) -> bool
```

Whether the film shows nothing of a recording: it has clips and all of them are scenes.

## with_scenes

```rust
pub fn with_scenes(&self, recorded_ms: u32) -> u32
```

The last moment that can be named: the end of the recording, or of the last scene after it.

## moved

```rust
pub fn moved(&mut self, to: impl Fn(u32) -> u32)
```

Puts everything that has a time through `to`: clips, zooms, cuts, speeds, layouts, marks, texts, effects, captions with their words, sounds with the parts and hits of their music, and camera moves. What has no length afterwards is gone; what had none before stays.

## Edge

```rust
pub struct Edge { pub at_ms: u32, pub from: bool, pub to: bool, pub melt_ms: u32 }
```

A place in the finished video where a scene begins (`to`) or ends (`from`), and for how long the window melts there.

## edges

```rust
pub fn edges(doc: &EditDoc, map: &TimeMap) -> Vec<Edge>
```

All of them, in the order of the film. Joins between two recorded clips are not among them.

## NEAR_MS

```rust
const NEAR_MS: u32 = 60;
```

A block that ends this near to an edge was meant to end on it: a model rounds its times, and a hand on the timeline is not exact either.

## fit

```rust
pub fn fit(edges: &[Edge], (start, end): (u32, u32)) -> ((u32, u32), (bool, bool))
```

Where a block that touches an edge really starts and ends, and which of its ends are hard cuts. At a hard cut it is there until the last picture (see `Look::flush`); where the window melts in, it stays until the window is there, or the ground would show between the two.
