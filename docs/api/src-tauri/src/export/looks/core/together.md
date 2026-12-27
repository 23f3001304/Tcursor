# src-tauri/src/export/looks/core/together.rs

Several poses of the window as one.

## near

```rust
fn near(a: f32) -> f32
```

The same angle, at most half a turn away from zero.

## held

```rust
fn held(v: f32, (free, most): (f32, f32)) -> f32
```

`v` itself up to `free`, then slower and slower and never past `most`.

## size

```rust
fn size(grow: f32) -> f32
```

The same for a size, so that growing and shrinking are held alike.

## Pose::weight

```rust
fn weight(&self) -> f32
```

How much of a pose is felt: nothing for a flat window, about 1 for a clear tilt.

## Pose::part

```rust
pub fn part(self, k: f32) -> Pose
```

A share of the pose, from the flat window to all of it. A turn goes the short way.

## together

```rust
pub fn together(all: &[(Pose, bool)], mid: P2) -> Pose
```

One pose alone is returned as it is. Of several, turns and moves add up and sizes multiply. Nodding, swinging and size are held back so the window never shows its edge or its back. `true` marks a pose that may turn all the way around, and its swing is not held back.

The point the window turns around is the mean of the poses' points by weight. A pose without a point counts for the middle of the window, but the stronger the poses with a point are, the less it counts, so a close-up keeps its place when the window also tilts. A flat pose has no weight, so nothing jumps when a look comes or goes.

### Behaviours

`together_tests.rs`.
