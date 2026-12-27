# src-tauri/src/export/gpu/device.rs

The one wgpu device of the process and the small builders every GPU pass uses (textures, uploads, passes, pipelines, bind groups).

## FORMAT

```rust
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
```

The format of the background, the layers and the finished frame. It keeps BGRA byte order, so the GPU and CPU engines return the same layout.

## align_up

```rust
pub fn align_up(v: u32, align: u32) -> u32
```

Rounds `v` up to a multiple of `align`. Used for wgpu's row alignment of buffer-to-texture copies. `align` must not be 0.

## shared_device

```rust
pub fn shared_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)>
```

The device and queue shared by every engine and FX pass. Opened on first call and cached for the process, `None` included, so a machine with no adapter is not asked again. Opening tries Vulkan alone first and then the primary backends, because asking every backend at once also starts the slowest ones, which takes over a second. The device asks for the adapter's own largest buffer and storage binding sizes.

## gpu_available

```rust
pub fn gpu_available() -> bool
```

True when a device could be opened. Opens it if needed.

## texture

```rust
pub fn texture(device: &wgpu::Device, label: &str, (w, h): (u32, u32), levels: u32, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture
```

A 2D texture with `levels` mip levels. A width or height of 0 is raised to 1.

## write_rect

```rust
pub fn write_rect(queue: &wgpu::Queue, tex: &wgpu::Texture, data: &[u8], row_bytes: u32, [x0, y0, x1, y1]: [u32; 4], px_bytes: u32)
```

Uploads the box `x0..x1`, `y0..y1` of a full picture `data` (rows of `row_bytes`) into the same place of mip 0.

## pass

```rust
pub fn pass<'e>(enc: &'e mut wgpu::CommandEncoder, label: &str, view: &wgpu::TextureView, keep: bool) -> wgpu::RenderPass<'e>
```

Begins a one-target render pass. `keep` loads what is there; otherwise the target is cleared to black.

## draw_pipeline

```rust
pub fn draw_pipeline(device: &wgpu::Device, label: &str, source: &str, layout: &wgpu::BindGroupLayout, target: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline
```

Compiles `source` into a pipeline with entry points `vs_main` and `fs_main`, no vertex buffers, one colour target.

## entry_pipeline

```rust
pub fn entry_pipeline(device: &wgpu::Device, (label, entry): (&str, &str), source: &str, layout: &wgpu::BindGroupLayout, target: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline
```

The same with another fragment entry point. `draw_pipeline` calls it with `fs_main`.

## tex_entry

```rust
pub fn tex_entry(binding: u32, stage: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry
```

Layout entry for a filterable float 2D texture.

## sampler_entry

```rust
pub fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry
```

Layout entry for a filtering sampler in the fragment stage.

## buffer_entry

```rust
pub fn buffer_entry(binding: u32, stage: wgpu::ShaderStages, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry
```

Layout entry for a uniform or storage buffer.

## linear_sampler

```rust
pub fn linear_sampler(device: &wgpu::Device) -> wgpu::Sampler
```

A sampler with linear filtering between texels and between mips.

## layout

```rust
pub fn layout(device: &wgpu::Device, label: &str, entries: &[wgpu::BindGroupLayoutEntry]) -> wgpu::BindGroupLayout
```

Bind group layout from `entries`.

## bind

```rust
pub fn bind(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, resources: Vec<wgpu::BindingResource>) -> wgpu::BindGroup
```

Bind group whose binding numbers are the positions in `resources`.
