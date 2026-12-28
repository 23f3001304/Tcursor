# src-tauri/src/export/looks/gpu/blue.rs

The picture of thresholds behind `blue_noise`.

## BLUE

128 by 128 numbers in which every value comes equally often and similar ones lie far apart. Made once by the void and cluster method and kept in `blue.bin`.

## blue

```rust
pub fn blue(device: &wgpu::Device, queue: &wgpu::Queue) -> TextureView
```

Puts it on the graphics card.
