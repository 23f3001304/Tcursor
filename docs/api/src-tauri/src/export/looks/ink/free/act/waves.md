# src-tauri/src/export/looks/ink/free/act/waves.rs

Waves: a movement that goes on as long as the text stands.

## drift

```rust
fn drift(phase: f32, k: f32) -> f32
```

Chance that glides from one value to the next, -1 to 1.

## swing

```rust
fn swing(shape: Shape, phase: f32, k: f32) -> f32
```

The value of a wave shape, one period per unit of `phase`. `Beat` is two knocks and a rest, `Hop` a jump, `Shake` a new value each period, `Round` the phase itself, for turning.

## sway

```rust
pub fn sway(at: &mut At, w: &Wave, i: usize, run: f32)
```

Adds wave `w` to the pose of part number `i`, delayed by `lag` for each part. A hop goes up. Size factors and room multiply and alpha is dimmed.
