# src-tauri/src/platform/windows/capture/live/stills.rs

The second best, where a live capture does not work: a still over and over.

## Stills

```rust
pub(super) struct Stills { _stop: Sender<()> }
```

Dropping it ends the thread, but does not wait for it. *Why:* taking a still of a window waits for the program that owns the
window, for ever if it hangs.

## beat

```rust
fn beat(target: &TargetId) -> Duration
```

100 ms for a display, 500 ms for a window, which has to draw itself every time.

## start

```rust
pub(super) fn start(target: TargetId, max_w: u32, to: Changes) -> Stills
```
