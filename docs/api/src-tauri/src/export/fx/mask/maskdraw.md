# src-tauri/src/export/fx/mask/maskdraw.rs

The CPU fallback for the Highlight mask, painting straight onto a BGRA frame. `fx_mask.wgsl` is the reference look, not this file: `select_fx` picks the GPU renderer whenever an adapter exists and the editor preview goes through the same selector, so on any machine with a GPU neither the export nor the preview runs this code. It is the adapter-less path, and the same standing rule `spotdraw` carries applies - where the two can diverge, this file moves toward the shader.

**Highlight only.** This file used to draw all three mask kinds, and carried a blur, a pixelate and a `blur_sigma` for the preview's CSS filter. Blur and Pixelate are no longer effects-pass work: they are applied to the decoded recording before compositing (`privacy.rs`, `veil.rs`), so `MaskDraw` no longer has a kind and this file has one job. With one job there is no stated approximation left between this file and the shader: the feather curve, the coverage and the multiply are line-for-line mirrors of `fx_mask.wgsl`, and `the_mask_and_grade_stages_agree_between_the_gpu_and_the_cpu` holds the two to within 3 of 255.

## draw_masks

```rust
pub fn draw_masks(out: &mut [u8], ow: u32, oh: u32, masks: &[MaskDraw])
```

Paints every highlight in `masks` onto the BGRA frame `out`, in the order given (which `masks_at` has already put in layer order). Skips any mask at alpha 0, and does nothing for an empty list - `alpha_zero_is_a_byte_identical_no_op` pins that a faded-out highlight leaves the frame byte for byte untouched, not merely close.

There is no snapshot of the frame and no ordering rule to keep: a highlight multiplies each pixel in place and never samples another, so two overlapping highlights simply stack, each dimming what the previous one left.

### The highlight

For each pixel, multiplies the three colour channels by `k = 1 - d * (1 - coverage)`, where `d = clamp(dim) * clamp(alpha)`. A mask whose `d` is 0 returns without visiting a pixel. Outside the rect the coverage is 0, so the pixel is multiplied by `1 - d`; well inside it, at full alpha, coverage is 1 and the pixel keeps its brightness. *Why it iterates the WHOLE frame:* the pixels it changes are precisely the ones outside the rect.

Coverage is `clamp(0.5 - rrect_sd(px + 0.5) / max(feather_px, 1), 0, 1) * alpha`: the half-pixel convention of `rrect_cov`, widened by the feather. Sampling at the pixel CENTRE (`+ 0.5`) is what keeps the edge from sitting half a pixel off the shader's. Because `alpha` is inside the coverage as well as in `d`, a highlight part way through its fade also dims its own inside slightly, by `dim * alpha * (1 - alpha)`, most at alpha 0.5; the shader does the same, and at full alpha the inside is untouched.

### Behaviors

- `highlight_darkens_the_outside_and_not_the_inside` - a `dim` 0.6 highlight over a flat 200 frame leaves a pixel inside the rect at 200 and one far outside at 80 (`200 * (1 - 0.6)`).
- `alpha_zero_is_a_byte_identical_no_op` - a highlight at alpha 0 over a patterned frame leaves every byte unchanged.

### Used by

- `src-tauri/src/export/fx/fxdraw.rs` (`CpuFx::apply`) - the first step of the CPU effect stack, before the grade, the video FX, the spotlight and the clicks.
- `src-tauri/src/export/fx/fx_state.rs` (`render`) - directly, for any highlight beyond the eighth, which the GPU uniform block has no slot for.
