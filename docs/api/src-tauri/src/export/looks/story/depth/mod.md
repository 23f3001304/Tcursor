# src-tauri/src/export/looks/story/depth/mod.rs

The gears of the looks that put the window into space.

## LOOKS

```rust
pub const LOOKS: &[Gear] = ..;
```

Each has its story time, and most have a shape with its corner and instance counts. `loose` marks those where the window leaves its place.

## space

```rust
const fn space(key: &'static str, tell: Tell) -> Gear
```

A gear with the usual six second story.

## side

```rust
fn side(n: &Now, key: &str) -> f32
```

-1 for the second choice of a setting, else 1.
