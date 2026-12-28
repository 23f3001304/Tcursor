# src-tauri/src/export/looks/core/space.rs

Curves and 3 by 3 matrices that map window units to the picture, and the pose of the window in space.

## smooth

```rust
pub fn smooth(t: f32, a: f32, b: f32) -> f32
```

0 before `a`, 1 after `b`, with a soft start and stop between.

## within

```rust
pub fn within(v: f32, lo: f32, hi: f32) -> f32
```

Keeps a number between two limits that are worked out. *Why not `clamp`:* that ends the program when `lo` is above `hi`, and a rounding, a tiny page or an odd number in a drawing is enough for it. Here the lower limit counts then.

## hold

```rust
pub fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32
```

Comes up from `a` to `b`, stays, and goes down from `c` to `d`.

## over

```rust
pub fn over(p: f32, k: f32) -> f32
```

A curve from 0 to 1 that goes a little past the end and settles. `k` sets how far.

## times

```rust
pub fn times(a: &Mat, b: &Mat) -> Mat
```

The matrix product `a` after `b`.

## invert

```rust
pub fn invert(m: &Mat) -> Mat
```

The way back. A matrix that cannot be undone, such as a plane seen from the side, gives all zeros.

## turn

```rust
pub fn turn(rx: f32, ry: f32, rz: f32) -> Mat
```

A rotation from angles in degrees: around y first, then x, then z.

## put

```rust
pub fn put(m: &Mat, [x, y]: P2) -> P2
```

Applies a matrix to a point, with the perspective divide.

## Pose

```rust
pub struct Pose { pub rx: f32, pub ry: f32, pub rz: f32, pub spin: f32, pub grow: f32, pub x: f32, pub y: f32, pub z: f32, pub off: f32, pub fov: f32, pub at: Option<P2>, pub to: Option<P2> }
```

Where the window stands. `at` is the point of the window it turns around, `to` where that point goes, `off` moves the plane along its normal and `spin` turns it in its own plane. `FLAT` is the resting pose.
