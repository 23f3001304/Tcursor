# src-tauri/src/ai/director/eyes/lit.rs

The picture that shows the AI what was found.

## around

```rust
fn around(shape: &[u8], w: usize) -> Option<[usize; 4]>
```

Where the shape is, in points.

## part

```rust
fn part(shape: &[u8], (w, h): (usize, usize)) -> [f32; 4]
```

The part of the picture that is shown. A small object is shown from near.

## lit

```rust
pub fn lit(g: &Glimpse) -> Result<(Vec<u8>, [f32; 4]), String>
```

A JPEG in which the object is lit with a line around it and all else is dark, and the part of the recording it shows.
