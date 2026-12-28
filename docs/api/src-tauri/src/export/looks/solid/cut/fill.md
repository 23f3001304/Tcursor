# src-tauri/src/export/looks/solid/cut/fill.rs

Fills the outline that a plane leaves in a body.

## P2

```rust
pub type P2 = [f32; 2];
```

A point of the plane.

## Side

```rust
pub type Side = [P2; 2];
```

An edge of the outline, with the inside of the body to its left.

## fill

```rust
pub fn fill(all: &[Side]) -> Vec<[P2; 4]>
```

The faces between the edges of the outline, found by going over it from the bottom up. Holes stay open.
