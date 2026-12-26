# src-tauri/src/export/cursor/draw/cursordraw.rs

Turns one frame's cursor state into stamps: click bounce, size, motion streak and the posed sprite.

## bounce_scale

```rust
pub fn bounce_scale(click_ms: &[u32], t_ms: u32, enabled: bool, intensity: f32) -> f32
```

A size multiplier that dips after a click. `click_ms` is the sorted `Down` times. With `dt` since the last click at most 180 ms it is `1 - 0.36 * intensity * (1 - dt / 180)`, else 1.0. 1.0 when disabled.

## cursor_px

```rust
pub fn cursor_px(size: f32, oh: u32, panel: f32) -> f32
```

The cursor canvas height in output pixels: `size` clamped to 0.4..3.0, times 3.3% of the output height, times `panel` (screen panel width over the full inset width).

## Look

```rust
pub struct Look { pub size_px: f32, pub blur: f32, pub bounce: f32, pub pose: BusyPose, pub alpha: f32 }
```

How the cursor looks on this frame.

## draw_cursor

```rust
pub fn draw_cursor(out: &mut Canvas, spr: &CursorSprite, recent: &Trail, look: &Look, clip: Clip)
```

Stamps the streak (`Trail::smear`) and then the cursor at the trail's head, with the busy pose's rotation and scale. The streak copies are never rotated: spinning each one reads as noise. `look.alpha` scales both. Does nothing on an empty trail.
