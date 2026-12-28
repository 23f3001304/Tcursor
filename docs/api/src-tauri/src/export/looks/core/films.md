# src-tauri/src/export/looks/core/films.rs

The pictures of the recording that a drawing can show, as they lie one after the other on the graphics card: the window as it is now, the stills, and last the webcam.

## Films

```rust
pub struct Films<'a> { pub window: [f32; 2], pub face: Option<[f32; 2]>, pub moments: &'a [u32], pub first: usize, pub last: usize }
```

`first` is where the moments of this drawing begin and `last` where the webcam lies. Of the sizes only the proportions count.

## Films::size

```rust
pub fn size(&self, f: Film) -> [f32; 2]
```

The size of a picture. A project without a webcam has 16:9 in its place.

## Films::nth

```rust
pub fn nth(&self, f: Film) -> Option<usize>
```

Its layer, or `None` when there is no such picture.
