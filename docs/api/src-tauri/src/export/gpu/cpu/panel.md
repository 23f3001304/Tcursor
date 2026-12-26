# src-tauri/src/export/gpu/cpu/panel.rs

Draws one rounded panel (picture, alpha, ring) into a BGRA frame for the CPU engine.

## draw_panel

```rust
pub fn draw_panel(dst: &mut [u8], dw: u32, dh: u32, src: &[u8], sw: u32, sh: u32, panel: Panel, shown: RectF)
```

Resizes the `shown` part of `src` to the panel's size and blends it with rounded-box coverage times `panel.alpha`, then strokes the ring when `ring_px > 0`. The panel origin is signed, so a panel partly off the frame is clipped, not moved to the corner. When the panel is opaque, the inner rectangle (inset by the radius plus 2) is copied without computing the distance field.

## resize_crop

```rust
pub fn resize_crop(src: &[u8], sw: u32, sh: u32, cx: f64, cy: f64, cw: f64, ch: f64, dst_w: u32, dst_h: u32) -> Vec<u8>
```

Resamples the crop `cx, cy, cw, ch` of a BGRA picture to `dst_w x dst_h`.

## rrect_sd_px

```rust
fn rrect_sd_px(tx: u32, ty: u32, pw: u32, ph: u32, r: f32) -> f32
```

Signed distance from a pixel centre to the rounded edge of a `pw x ph` panel; negative inside. The same formula as `edge` in `composite.wgsl`.

## blit

```rust
fn blit(dst: &mut [u8], dst_w: u32, dst_h: u32, src: &[u8], src_w: u32, src_h: u32, ox: i32, oy: i32, opaque_inner: Option<(u32, u32, u32, u32)>, alpha: impl Fn(u32, u32) -> f32)
```

Blends a panel-sized picture at `(ox, oy)`, skipping pixels outside the frame.

## blit_ring

```rust
fn blit_ring(dst: &mut [u8], dw: u32, dh: u32, pw: u32, ph: u32, ox: i32, oy: i32, r: f32, ring_px: f32, ring_color: [u8; 3], a: f32)
```

Blends `ring_color` (RGB) over the band `ring_px` wide just inside the panel edge, as the shader does.
