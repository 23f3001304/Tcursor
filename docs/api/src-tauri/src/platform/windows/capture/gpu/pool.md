# src-tauri/src/platform/windows/capture/gpu/pool.rs

The pictures a capture draws into. The encoder reads a picture some time after it was handed over, so each frame needs one nobody else is using; reusing them keeps graphics memory flat. Two pictures are enough for a whole take on the development machine.

## Shelf

```rust
type Shelf = Mutex<Vec<Canvas>>;
```

The pictures that are free.

## Pool

```rust
pub struct Pool {
    device: ID3D11Device,
    dims: (u32, u32),
    shelf: Arc<Shelf>,
}
```

One per capture, because textures belong to the capture's own graphics device.

## Pool::new

```rust
pub fn new(device: &ID3D11Device, dims: (u32, u32)) -> Self
```

An empty pool for pictures of `dims`.

## Pool::take

```rust
pub fn take(&self) -> anyhow::Result<Picture>
```

A free picture, or a new one if none is free.

## Picture

```rust
pub struct Picture {
    canvas: Option<Canvas>,
    shelf: Weak<Shelf>,
}
```

A picture that goes back on the shelf when its last owner drops it. `shelf` is weak, so a picture that outlives its capture is simply freed.

## Picture::canvas

```rust
pub fn canvas(&self) -> &Canvas
```

The texture to draw into.

## Picture::surface

```rust
pub fn surface(&self) -> IDirect3DSurface
```

The same picture as the encoder wants it.
