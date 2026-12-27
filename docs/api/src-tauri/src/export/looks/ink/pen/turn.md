# src-tauri/src/export/looks/ink/pen/turn.rs

Flat transforms with perspective, used for everything the pen draws.

## Turn

```rust
pub type Turn = [f32; 8];
```

`x' = (a x + c y + e) / w`, `y' = (b x + d y + f) / w`, `w = g x + h y + 1`, in the order a to h. With `g` and `h` at 0 it is an ordinary canvas transform.

## STILL

```rust
pub const STILL: Turn = ..;
```

Changes nothing.

## flat

```rust
pub const fn flat([a, b, c, d, e, f]: [f32; 6]) -> Turn
```

A transform without perspective.

## LEAST

```rust
const LEAST: f32 = 1e-6;
```

The smallest divisor.

## after

```rust
pub fn after(m: &Turn, n: &Turn) -> Turn
```

`n` first, then `m`.

## undo

```rust
pub fn undo(m: &Turn) -> Turn
```

The way back. A shape with no area gives zeros.

## whole

```rust
pub fn whole(m: &Turn) -> Mat
```

The transform as a 3 by 3 matrix.

## of

```rust
pub fn of(m: &Mat) -> Turn
```

A matrix as a transform, scaled so its last element is 1.

## away

```rust
pub fn away(m: &Turn, [x, y]: [f32; 2]) -> f32
```

The divisor `w` at a point: 1 at the shape's middle, 0 at the eye.

## put

```rust
pub fn put(m: &Turn, [x, y]: [f32; 2]) -> [f32; 2]
```

Applies the transform to a point.
