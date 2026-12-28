# src-tauri/src/edit/ops/sceneops.rs

The edits of a scene. `clipops` sends clips without a recording here.

## SHORTEST

```rust
pub const SHORTEST: u32 = 200;
```

The shortest scene in milliseconds.

## LONGEST

```rust
pub const LONGEST: u32 = 600_000;
```

The longest one: ten minutes.

## EDGE

```rust
const EDGE: u32 = 120;
```

Nearer to the edge of a clip than this, a scene goes beside the clip and does not split it. A sliver of a clip is of no use to anybody.

## place

```rust
fn place(doc: &mut EditDoc, at_ms: u32, full: u32) -> usize
```

The place in the order for a scene that was asked for at a moment of the recording. In the middle of a clip it splits the clip there.

## add

```rust
pub fn add(doc: &mut EditDoc, at_ms: Option<u32>, ms: u32)
```

Puts `ms` of empty film in front of a moment, or at the end of the video. It gets the time right after the last scene. A video without clips first gets one that holds what the trim keeps.

## resize

```rust
pub fn resize(doc: &mut EditDoc, id: &str, ms: u32)
```

Sets the length. When it grows, everything behind it on the clock makes room, and what ended with the scene still does. When it shrinks, what stands on it keeps its times.

## reach

```rust
pub fn reach(doc: &mut EditDoc, id: &str, start_ms: Option<u32>, end_ms: Option<u32>)
```

A new start and end, for somebody who pulls at its edges. The start cannot go back into another scene or into the recording.

## remove

```rust
pub fn remove(doc: &mut EditDoc, id: &str)
```

Takes it out with everything that stands on it, and moves what is behind it forward. A scene of which another clip shows a part stays on the clock.
