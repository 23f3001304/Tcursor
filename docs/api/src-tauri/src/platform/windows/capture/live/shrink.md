# src-tauri/src/platform/windows/capture/live/shrink.rs

Makes a frame small on the graphics card, so that only the small picture has to be read back.

## halvings

```rust
pub(super) fn halvings(w: u32, max_w: u32) -> u32
```

How often a width can be halved and still be at least `max_w`. The picture in the card is then never blown up.

## Sheets

```rust
struct Sheets { size: (u32, u32), level: u32, small: (u32, u32), whole: ID3D11Texture2D, view: ID3D11ShaderResourceView, out: ID3D11Texture2D }
```

The textures for one size of frame: the whole frame with its smaller copies, and the small one that the processor can read.

## Sheets::new

```rust
fn new(device: &ID3D11Device, size: (u32, u32), max_w: u32) -> anyhow::Result<Self>
```

## texture

```rust
fn texture(device: &ID3D11Device, (w, h): (u32, u32), like: D3D11_TEXTURE2D_DESC) -> anyhow::Result<ID3D11Texture2D>
```

A texture of this size, the rest as in `like`.

## Shrink

```rust
pub(super) struct Shrink { device: ID3D11Device, context: ID3D11DeviceContext, max_w: u32, sheets: Option<Sheets> }
```

## Shrink::take

```rust
pub fn take(&mut self, frame: &ID3D11Texture2D, size: (u32, u32)) -> anyhow::Result<()>
```

Copies a frame, which stays on the graphics card. The making small and the reading back wait until somebody asks (`read`), so
frames that are skipped cost almost nothing. A new size gets new sheets.
