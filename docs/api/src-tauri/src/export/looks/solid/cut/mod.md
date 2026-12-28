# src-tauri/src/export/looks/solid/cut/mod.rs

Cuts a body open with one plane or the corner of several.

## Plane

```rust
pub struct Plane {
    pub way: P3,
    pub at: f32,
}
```

What lies further in `way` than `at` goes.

## Cut

```rust
pub struct Cut {
    pub rest: Arc<Mesh>,
    pub open: Option<Arc<Mesh>>,
}
```

What is left of a body, and the faces that fill the holes.

## cut

```rust
pub fn cut(mesh: &Arc<Mesh>, planes: &[Plane]) -> Cut
```

Of several planes only the corner goes where all of them meet. The open faces go around holes, so a hollow body shows its wall. The last results are kept.
