# src-tauri/src/export/looks/plan/clicks.rs

Puts the recording's clicks onto the clock of the finished video, after cuts, speed changes and reordered clips.

## Click

```rust
pub struct Click { pub out_ms: u32, pub at: FramePoint }
```

A click at its time in the finished video and its place in the recording.

## on_output

```rust
pub fn on_output(plan: &[u64], breaks: &[usize], fps: u64, clicks: &[(u32, FramePoint)]) -> Vec<Click>
```

A click belongs to the first output frame that shows it. One in a removed piece is left out, and one in a clip used twice appears twice. `breaks` split the frame plan into runs that are searched one by one. The result is in time order.
