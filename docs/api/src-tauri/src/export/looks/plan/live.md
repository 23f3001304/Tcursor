# src-tauri/src/export/looks/plan/live.rs

Which looks are on at one moment of the finished video.

## Live

```rust
pub struct Live<'a> { pub look: &'a Look, pub entry: &'static Entry, pub gear: &'static Gear, pub run: f32, pub len: f32, pub open: (bool, bool) }
```

A look that is on, with its seconds into the block. `open` says at which end there is nothing to come from or go to: the block touches the start or the end of the video, it is a text on a flat colour (`covers`), or it is a change-over that such a text lies right next to. Without the last two, the app flashed up for some frames between a red change-over and the word on red after it.

## NEAR_MS

Less than half a frame. Two blocks this near to each other touch.

## covers

```rust
pub fn covers(look: &Look) -> bool
```

Whether the look is words on a flat ground, which hide the whole picture from their first moment to their last. The drawing order and the checks of the AI ask it too.

## covered

```rust
fn covered(looks: &[Look], ms: u32) -> bool
```

Whether such a ground is on at a moment.

## Live::edge

```rust
pub fn edge(&self, secs: f32) -> f32
```

0 to 1 at the ends of the block over `secs`. An open end and a whole-video look do not fade.

## live_at

```rust
pub fn live_at(looks: &[Look], out_ms: u32, all_ms: u32) -> Vec<Live<'_>>
```

All looks that are on, in the order they are drawn: place by place, and within a place the ones for the whole video first, then layer by layer, then the one added later. So the higher row lies on top. Only of change-overs there is never more than one: the topmost. The editor marks covered change-overs by the same rule. A change-over cannot be set for the whole video.

## cut_at

```rust
pub fn cut_at(looks: &[Look], out_ms: u32) -> Option<Live<'_>>
```

The live change-over, if there is one.
