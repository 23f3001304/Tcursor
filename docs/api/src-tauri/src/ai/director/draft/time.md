# src-tauri/src/ai/director/draft/time.rs

The one place where times change their meaning. The AI speaks in seconds of the recording, always. The edit keeps milliseconds of the recording. The finished video has its own clock, because cuts, speed changes and moved clips shift it, and only the renderer and a few answers need that one.

## CLOCK

The sentence about times that ends the description of every tool that takes or gives one.

Scenes have a time after the end of the recording, and the sentence says that too.

## to_ms

```rust
pub fn to_ms(secs: f64) -> Option<u32>
```

Seconds to milliseconds. `None` for a negative or absurd time.

## say

```rust
pub fn say(ms: u32) -> String
```

A time as the AI reads it: seconds, two decimals at most, no empty ones. `4000` is `4`.

## say_span

Two times as `4 to 8.5`.

## Clock

The time map of one state of the draft. Built again for each question, since an op may have changed it.

## of

```rust
pub fn of(doc: &EditDoc, dur_ms: u32) -> Clock
```

The clock of this edit: its trim, cuts, speeds and clips.

## finished_ms

How long the finished video is.

## finished_at

```rust
pub fn finished_at(&self, ms: u32) -> Option<u32>
```

Where a moment of the recording lies in the finished video. `None` when it is cut away, trimmed off, or belongs to no clip. *Why not the map's own answer:* that one moves such a moment to the nearest place that is kept, and the AI would be shown something else than it asked for.

## nearest

The same for a moment that may be the very end of a part that is kept, such as the end of the video.

## recorded_at

A moment of the finished video back on the recording's clock.

## shown_ms

How long a stretch of the recording lasts in the finished video. A stretch at double speed counts half, and one that is cut counts nothing.

## kept

The stretches that are kept, in the order in which the finished video plays them. Neighbours that only differ in speed are one.

### Used by

- `ops/read.rs` (`to_ms`), `workspace.rs` (`Clock`), the tools and the checks.

A scene is always a stretch of its own, also where its time goes on from the clip before it.
