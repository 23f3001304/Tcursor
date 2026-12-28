# src-tauri/src/export/looks/solid/draw/tile/cover/slice.rs

A part of the scene by its depth.

## Slice

```rust
pub struct Slice {
    pub from: f32,
    pub to: f32,
}
```

Only what lies between these depths is drawn. All of it by default.

## Slice::has

```rust
pub fn has(&self, f: &Face, middle: f32) -> bool
```

Whether a face lies in it at a pixel. All spots of the face in this pixel follow that, or two slices that meet there would both fill only a part of it.

## Slice::meets

```rust
pub fn meets(&self, [lo, hi]: [f32; 2]) -> bool
```

Whether anything between two depths may lie in it.

## Cover::mean

```rust
pub fn mean(&self, pixel: usize) -> Option<f32>
```

How deep the solid things are that are seen in a pixel with more than one, on the average.

## Cover::filled

```rust
pub fn filled(&self, pixel: usize) -> Mask
```

The spots of a pixel at which anything is seen.
