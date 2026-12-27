# src-tauri/src/export/looks/solid/shapes/round/mod.rs

Bodies that go around the upright axis.

## ball

```rust
pub fn ball(radius: f32) -> Arc<Mesh>
```

A ball of radius `r`.

## capsule

```rust
pub fn capsule(long: f32, radius: f32) -> Arc<Mesh>
```

A pill, `long` from end to end.

## tube

```rust
pub fn tube(long: f32, radius: f32, inner: f32, round: f32) -> Arc<Mesh>
```

A tube `long` high. `inner` is the radius of its hole, 0 for a solid one, and `round` softens its edges.

## cone

```rust
pub fn cone(long: f32, low: f32, top: f32, round: f32) -> Arc<Mesh>
```

A cone that ends in a flat top of radius `top`, 0 for a point.

## ring

```rust
pub fn ring(radius: f32, thick: f32) -> Arc<Mesh>
```

A ring that lies flat. `radius` goes to the middle of its body, which is `thick` in radius.

## turned

```rust
pub fn turned(line: &[[f32; 2]], smooth: bool) -> Arc<Mesh>
```

A line of [distance from the axis, height] from the bottom to the top, turned around the upright axis. `smooth` runs a curve through the points, otherwise every point is an edge.
