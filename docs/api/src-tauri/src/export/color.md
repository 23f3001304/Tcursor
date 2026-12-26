# src-tauri/src/export/color.rs

nv12 and BGRA conversion on the CPU, and the choice of YUV matrix for a video. The GPU engine decodes with the same coefficients in `composite.wgsl` and encodes with `pack.wgsl`.

## Matrix

```rust
pub enum Matrix { Bt601, #[default] Bt709, Bt2020 }
```

The colour matrix of a YUV picture (limited range).

## Matrix::tag

```rust
pub fn tag(self) -> &'static str
```

FFmpeg's name for the matrix, for a file that has to say which one it holds (`preview_track::proxy_filter`).

## Matrix::decode

```rust
pub fn decode(self) -> [f32; 4]
```

The chroma coefficients `[rv, gu, gv, bu]`, already scaled for limited range.

## matrix_of

```rust
pub fn matrix_of(tag: &str, codec: &str, writer: &str, height: u32) -> Matrix
```

The matrix from the stream's `color_space` tag. Untagged video follows its writer: Media Foundation (the recorder) writes BT.709 above 576 lines and BT.601 at or below, while ffmpeg's converter writes BT.601 at every size. So an untagged H.264 stream over 576 lines not written by `Lavc` is BT.709, anything else BT.601.

## yuv_to_rgb

```rust
pub fn yuv_to_rgb(m: Matrix, y: f32, u: f32, v: f32) -> (u8, u8, u8)
```

One limited-range sample to RGB.

## clamp8

```rust
fn clamp8(v: f32) -> u8
```

Rounds and clamps to a byte.

## uv_index

```rust
fn uv_index(w: usize, h: usize, x: usize, y: usize) -> usize
```

Offset of the UV pair covering pixel `(x, y)`.

## nv12_to_bgra

```rust
pub fn nv12_to_bgra(nv12: &[u8], w: u32, h: u32, m: Matrix) -> Vec<u8>
```

A whole picture to BGRA with alpha 255, rows in parallel. Used by the CPU engine.

## luma

```rust
fn luma(p: [f32; 3]) -> f32
```

BT.709 limited-range luma of an RGB pixel.

## chroma

```rust
fn chroma(p: [f32; 3]) -> (f32, f32)
```

BT.709 limited-range Cb and Cr.

## bgra_to_nv12

```rust
pub fn bgra_to_nv12(bgra: &[u8], w: u32, h: u32) -> Vec<u8>
```

BGRA to BT.709 limited-range nv12 with chroma sited on the left luma column (weights 1, 2, 1 across, two rows down), as H.264 expects. The CPU twin of `pack.wgsl`.
