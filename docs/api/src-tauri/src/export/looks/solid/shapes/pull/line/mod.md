# src-tauri/src/export/looks/solid/shapes/pull/line/mod.rs

Outlines in order: which one is a hole in which other one, all going around the same way.

## P2

```rust
pub type P2 = [f32; 2];
```

A point of an outline.

## Body

```rust
pub struct Body {
    pub loops: Vec<Vec<P2>>,
}
```

Points of one outline without its holes, and the holes in it. The outline goes around against the clock with y up, the holes with it: the ink is always on the left.

## area

```rust
pub fn area(l: &[P2]) -> f32
```

What an outline holds, below zero when it goes with the clock.

## untangled

```rust
pub fn untangled(all: Vec<Vec<P2>>) -> Vec<Body>
```

Outlines that may have come to cross themselves, as clean ones.

## bodies

```rust
pub fn bodies(edges: &[[P2; 2]], round: f32) -> Vec<Body>
```

Outlines given as pieces with y down, sorted into bodies with y up. Where outlines lie on each other they become one. Corners are made as round as `round`.
