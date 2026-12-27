# src-tauri/src/export/looks/solid/light/map/spare.rs

Lists that are used again by the next picture.

## spare

```rust
pub fn spare<T: Copy + Send + 'static>(n: usize, v: T) -> Vec<T>
```

A list of `n` times `v`. Asking the system for memory again in every frame takes longer than the drawing, so lists that were given back are used again, those of the same size first.

## give

```rust
pub fn give<T: Copy + Send + 'static>(list: Vec<T>)
```

Gives a list back for the next one who asks.
