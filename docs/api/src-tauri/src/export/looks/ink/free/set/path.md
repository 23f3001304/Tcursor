# src-tauri/src/export/looks/ink/free/set/path.rs

Puts a straight line of text onto a wave, an arc or a circle. `bend` sets how much, and its sign which way.

## Stand

```rust
pub struct Stand {
    pub at: [f32; 2],
    pub turn: f32,
}
```

Where a point of the straight text goes and how far it is turned there, in radians.

## LEAST_BEND

```rust
const LEAST_BEND: f32 = 0.02;
```

An arc bent less than this is straight.

## stand

```rust
pub fn stand(set: &Set, spot: &Spot, [x, y]: [f32; 2]) -> Stand
```

The place of a point of the text on its path.

## radius

```rust
pub fn radius(set: &Set) -> f32
```

The radius of the circle the text goes around once, with a gap where the ends meet.

## ring

```rust
fn ring(a: f32, y: f32, r: f32, up: bool, middle: impl Fn(f32) -> f32) -> Stand
```

A point on a ring at angle `a`. With `up` the letters stand on the outside, else they hang inside.

## size

```rust
pub fn size(set: &Set, spot: &Spot) -> [f32; 2]
```

The width and height of the text once on its path.
