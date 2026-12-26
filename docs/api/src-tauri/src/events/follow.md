# src-tauri/src/events/follow.rs

Keeps the pointer on the same spot of the picture while the recorded window moves or is resized. The capture follows the window, so raw desktop coordinates stop matching the pixels unless every sample is mapped through where the window is now. The mapped points land in the take's one `ScreenInfo`, so nothing downstream changes.

Pinned by the tests at the foot of the file.

## STILL_MS

```rust
const STILL_MS: u64 = 100;
```

How long the window must rest before it no longer counts as moving.

## Source

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub target: TargetId,
    pub at: CaptureGeometry,
    pub canvas: ScreenInfo,
    pub scaled: bool,
}
```

What the pointer tracker is following.

- `target` - the recorded display or window.
- `at` - where it is now.
- `canvas` - the take's own `ScreenInfo`.
- `scaled` - `true` when the recorder scales a different size into the canvas (the GPU path). `false` for the compatibility recorder, which crops, so only the origin moves. `start_take` passes `VideoSink::supports_switch`.

## Source::remap

```rust
fn remap(&self) -> Option<Remap>
```

The mapping for where the source is now, or `None` when points need no change. Not `scaled`: `Remap::shifted`, only if the origin differs from the canvas'. `scaled`: `Remap::for_switch`, only if origin or size differ.

## Follow

```rust
pub struct Follow {
    source: Source,
    remap: Option<Remap>,
    moved_ms: Option<u64>,
}
```

The state the mouse hook holds: the source, its current mapping, and when it last moved.

## Follow::new

```rust
pub fn new(source: Source) -> Self
```

Builds the mapping for the starting position. It does not count as a move.

## Follow::target

```rust
pub fn target(&self) -> TargetId
```

The target the poll should ask the bounds of.

## Follow::seen

```rust
pub fn seen(&mut self, now_ms: u64, at: CaptureGeometry)
```

Takes a fresh rectangle. When it differs, rebuilds the mapping and records `now_ms`.

## Follow::moving

```rust
pub fn moving(&self, now_ms: u64) -> bool
```

True for `STILL_MS` after the last change. The hook's moves are dropped during that time, because the hook runs before the window under the pointer has followed it. Test: `a_window_counts_as_moving_until_it_has_been_still_a_moment`.

## Follow::place

```rust
pub fn place(&self, x: i32, y: i32) -> (i32, i32)
```

One desktop point mapped onto the canvas. A point outside the source stays outside. Tests: `a_window_that_stays_put_keeps_every_position`, `a_moved_window_keeps_the_pointer_on_the_same_spot_of_the_picture`, `a_resized_window_is_fitted_the_way_its_picture_is`, `the_compatibility_recorder_crops_a_resized_window_and_so_does_the_pointer`.
