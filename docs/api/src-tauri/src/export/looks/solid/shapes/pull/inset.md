# src-tauri/src/export/looks/solid/shapes/pull/inset.rs

Where the round edge of a pulled body ends on its front.

## Rim

```rust
pub struct Rim {
    pub outer: Vec<P2>,
    pub inner: Vec<P2>,
    pub ways: Vec<[P2; 2]>,
    pub depth: Vec<f32>,
}
```

An outline and the line where its round edge ends. `ways` are the ways the surface looks before and after each corner, `depth` how deep the edge goes there.

## inset

```rust
pub fn inset(b: &Body, round: f32) -> Vec<Rim>
```

The rims of a body and its holes for an edge that is `round` deep. Where the body is too thin the edge gets less deep.
