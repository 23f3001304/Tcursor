# src-tauri/src/objects/find/edge/sums.rs

Means over squares, as fast for large ones as for small ones.

## mean

```rust
pub fn mean(src: &[f32], w: usize, r: usize) -> Vec<f32>
```

The mean of a square around every point.

## explained

```rust
fn explained(s: [f32; 6], v: Three) -> Three
```

How much each of the three colours explains of a change.

## along

```rust
pub fn along(by: &[Vec<f32>; 3], v: &[f32], w: usize, r: usize) -> Vec<f32>
```

Smooths something but keeps an edge wherever the picture has one, also one between two colours that are equally bright.
