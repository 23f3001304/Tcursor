# src-tauri/src/export/scene/soften.rs

The background blur and the grain that hides gradient banding.

## PASSES

```rust
const PASSES: usize = 3;
```

Three box passes in a row look like a Gaussian.

## grain

```rust
pub fn grain(x: usize, y: usize) -> f32
```

A fixed threshold in 0..1 for each pixel. Rounding a slow ramp against it instead of against a half turns the steps of an 8-bit gradient into fine grain.

## pass_radius

```rust
fn pass_radius(r: usize) -> usize
```

The radius that makes `PASSES` boxes spread as far as one box of radius `r`.

## slide

```rust
fn slide(from: &[[u32; 4]], to: &mut [[u32; 4]], r: usize)
```

One box pass over a line with a running sum; the ends repeat the edge pixel.

## soften_line

```rust
fn soften_line(line: &mut Vec<[u32; 4]>, spare: &mut Vec<[u32; 4]>, r: usize)
```

All passes over one line.

## turned

```rust
fn turned<T: Copy + Default + Send + Sync>(px: &[T], w: usize) -> Vec<T>
```

The picture transposed, in bands of 16 columns, in parallel.

## soften_lines

```rust
fn soften_lines(px: &mut [[u16; 4]], w: usize, r: usize)
```

Softens every row, in parallel.

## soften

```rust
pub fn soften(buf: &mut [u8], w: usize, r: usize)
```

Blurs a BGRA picture of width `w`: rows, transpose, rows again, transpose back, in 16-bit precision, then rounds against `grain`. A radius or width of 0 does nothing.
