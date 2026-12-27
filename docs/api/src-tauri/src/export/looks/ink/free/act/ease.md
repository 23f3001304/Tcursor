# src-tauri/src/export/looks/ink/free/act/ease.rs

The easing curves of steps and of the formula functions `ease`, `spring` and `bounce`.

## bounce

```rust
fn bounce(p: f32) -> f32
```

Falls and bounces three times.

## ease

```rust
pub fn ease(e: Ease, p: f32) -> f32
```

How far a movement is when the share `p` of its time has passed. 0 and 1 stay 0 and 1. `Over` and `Spring` go past 1 and return; the result is at most 1.6. `Ticks` moves in six jumps.
