# src-tauri/src/export/looks/gpu/pipes/build.rs

Turns a short description of a pipeline into the pipeline.

## Spec

```rust
pub struct Spec<'a> { .. }
```

What one pipeline differs in from the others: shader, entry points, bindings, target, blending, depth and whether it draws `Quad`s.

## build

```rust
pub fn build(device: &wgpu::Device, s: Spec) -> Pipe
```

A pass with depth has four samples. One that does not blend takes its alpha for how many of them it covers.
