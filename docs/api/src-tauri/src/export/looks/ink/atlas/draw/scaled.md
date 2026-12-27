# src-tauri/src/export/looks/ink/atlas/draw/scaled.rs

A picture at another size, for the cell of a pictured letter.

## under

```rust
fn under(at: usize, from: f32, long: f32, n: usize) -> impl Iterator<Item = (usize, f32)>
```

Which texels of a source line of `n` lie under one drawn texel, and how much of each. INVARIANT: what lies under one is never less than a whole source texel, so an enlarged picture is smooth, and at its edge only as much is missing as the edge leaves uncovered.

## added

Adds a weighted colour.

## copied

A picture shown at its own size on whole texels is copied, not sampled, so it stays as sharp as it was made.

## scaled

```rust
pub fn scaled(of: &Image, from: [f32; 2], long: [f32; 2], [w, h]: [usize; 2]) -> Vec<u8>
```

The picture as `w` by `h` RGBA texels, covering `long` texels from `from` on. A picture without pixels gives a clear cell.
