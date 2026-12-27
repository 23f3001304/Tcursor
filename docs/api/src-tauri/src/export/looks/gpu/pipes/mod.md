# src-tauri/src/export/looks/gpu/pipes/mod.rs

Builds every shader pipeline of the looks on first use and keeps it.

## HDR

```rust
pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
```

The format of the pictures passed between steps.

## SAMPLES

```rust
pub const SAMPLES: u32 = 4;
```

Samples per pixel for shapes in space.

## Stand

```rust
pub enum Stand { Alone, Holds, Inner }
```

How a shape in space is drawn. `Alone`: over the picture. `Holds`: its window's picture is another shape, so it is only there where that one is. `Inner`: it will be the next shape's window and is drawn without the wallpaper, see-through where there is nothing.

## Pipes

```rust
pub struct Pipes { .. }
```

The cache of pipelines and the three bind group layouts they share.

## OWN

```rust
const OWN: &str = " own ";
```

Marks a cache key of a shader with its own code.

## OWN_KEPT

```rust
const OWN_KEPT: usize = 96;
```

How many of those are kept.

## Pipes::forget

```rust
fn forget(&mut self, key: &str)
```

Before a new own shader is added to a full set, all of them are dropped. Someone typing a formula makes a new shader with every letter.

## Pipes::fx

```rust
pub fn fx(&mut self, name: &str, own: Option<&Own>) -> Option<Pipe>
```

The full picture pass of one shader section. `None` when there is no section of that name. With its own code the pipeline is kept under the code's key.

## Pipes::dabs

```rust
pub fn dabs(&mut self, name: &str) -> Option<Pipe>
```

The pass that draws many small sprites over the picture, blended.

## Pipes::mesh

```rust
pub fn mesh(&mut self, name: &str, stand: Stand, own: Option<&Own>) -> Option<[Pipe; 3]>
```

The three pipelines of a shape: what is behind it, the shape and its shadow. `Holds` and `Inner` blend the shape over what is behind it, `Alone` only covers samples. Glass sheets that stand alone are blended in their own order without writing depth.

## Pipes::scene

```rust
pub fn scene(&mut self, fs: &'static str) -> Option<Pipe>
```

A pass of the scene shader, either `fs_scene` or `fs_join`.

## Pipes::onto

```rust
pub fn onto(&mut self, fs: &'static str) -> Option<Pipe>
```

Lays the pointer over the window's own picture (`fs_hand`) or puts a finished shape in its place (`fs_keep`), see-through parts too, by as much as the pass's blend constant says.

## Pipes::ink

```rust
pub fn ink(&mut self, own: Option<&Own>) -> Option<Pipe>
```

Draws words and shapes as one instance per `Quad`, with the text's own texture code if it has one.

## Pipes::copy

```rust
pub fn copy(&mut self, fs: &'static str, to: TextureFormat) -> Option<Pipe>
```

A copy or shrink pass. `fs_soft` comes from the down shader, every other entry from the copy shader.

## Pipe

```rust
pub type Pipe = Arc<wgpu::RenderPipeline>;
```

A shared pipeline.

## DEEP

```rust
pub const DEEP: TextureFormat = TextureFormat::Depth24Plus;
```

The depth format for shapes in space.

## SHEET

```rust
pub const SHEET: TextureFormat = TextureFormat::Rgba8Unorm;
```

The format of the sheet words are drawn on.

## Pipes::new

```rust
pub fn new(device: &Arc<wgpu::Device>) -> Pipes
```

An empty cache with its bind group layouts.

## Pipes::sea

```rust
pub fn sea(&mut self) -> Option<Pipe>
```

The pass that draws a moving sea.
