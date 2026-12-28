# src-tauri/src/edit/art/patch/check/nest.rs

Drawings that lie in drawings.

## MAX_INNER

```rust
const MAX_INNER: usize = 3
```

How many may lie in each other below the first one.

## layers

```rust
fn layers(art: &Art) -> usize
```

How many do.

## nested

```rust
pub fn nested(art: &Art) -> Result<(), String>
```

Refuses a drawing with too many layers, or with more than `MAX_ALL` parts in all of them together.
