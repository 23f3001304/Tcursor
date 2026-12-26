# src-tauri/src/export/pipeline/pngio.rs

PNG decoding in process, for cursor sprites and icons.

## rgba

```rust
pub fn rgba(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)>
```

Decodes a PNG to 8-bit RGBA with its width and height. Palette, RGB, 16-bit and grayscale inputs are expanded; gray with alpha is spread over the colour channels. `None` when it cannot be decoded.

## bgra

```rust
pub fn bgra(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)>
```

`rgba` with red and blue swapped.

Test: `every_kind_of_png_comes_out_as_blue_green_red_alpha`.
