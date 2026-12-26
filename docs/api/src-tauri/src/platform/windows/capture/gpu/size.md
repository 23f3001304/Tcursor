# src-tauri/src/platform/windows/capture/gpu/size.rs

Decides when a capture's frame size is worth telling. A window being dragged larger delivers a new size every frame, and only the size it comes to rest at matters.

## SETTLED_MS

```rust
const SETTLED_MS: u64 = 250;
```

How long a changed size must rest before it is told.

## SizeWatch

```rust
#[derive(Default)]
pub struct SizeWatch {
    told: Option<(u32, u32)>,
    now: (u32, u32),
    since: u64,
}
```

The size last told, the size seen now, and when `now` first appeared. One per capture, so a replacement capture after a switch tells its first size again.

## SizeWatch::saw

```rust
pub fn saw(&mut self, dims: (u32, u32), at_ms: u64)
```

Notes a frame's size. `since` moves only when the size changes.

## SizeWatch::settled

```rust
pub fn settled(&mut self, now_ms: u64) -> Option<(u64, (u32, u32))>
```

The size to tell, with the time it first appeared. The first size is told at once. A later one waits `SETTLED_MS`. A size already told, or no size yet, gives `None`.

Tests: `the_first_size_is_told_at_once`, `a_window_being_dragged_larger_is_told_once_it_has_stopped`, `a_size_that_came_and_went_is_never_told`.
