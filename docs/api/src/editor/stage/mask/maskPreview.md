# src/editor/stage/mask/maskPreview.ts

The preview's mirror of `export::fx::mask::fx_masks`: the same projection from a mask's canvas-fraction rect to the output rectangle one frame draws, in TypeScript, so the editor stage shows what the export will write. It serves two callers: `drawMasks`, which draws the Highlights from it, and the stage's drag box (`useMaskDrag`), which places itself from its rectangle for a selected mask of ANY kind - which is why `maskDraws` still returns Blur and Pixelate masks although nothing draws them from here.

**Blur and Pixelate are not drawn from this file.** They are applied to the screen frame itself, in the video's own pixels, before it is composited, so their rect never goes through the layout or the camera: `privacy.ts` decides which are live and how large they are, `privacyLayer.ts` draws them. What is left here for them is the defaults and the sigma conversion below, which `privacy.ts` imports.

**The twenty-four row table is the SAME table.** `maskPreview.test.ts` pins the numbers `fx_masks_table_tests.rs` pins, generated once on the Rust side by `cargo test --lib print_mask_parity_table -- --ignored --nocapture` and retyped here. They are not regenerated from this file, and neither side's rows are hand-edited: a divergence between the two projections is then a failing test rather than a look bug nobody notices.

**Why the backend FX overlay cannot carry a mask** (spec 2.4). `export/preview/preview_fx.rs` recovers straight alpha from two renders, one over black and one over white: `a = 1 - (white - black) / 255`. A blur of solid black is solid black and a blur of solid white is solid white, so the difference is 255 everywhere and the recovered alpha is 0. A mask is not expressible as an over-composite, which is why the stage paints its own (`drawMasks` for a highlight, `applyPrivacy` for a blur or pixelate) rather than asking the backend, and why `preview_fx.rs` is untouched by this feature.

**The three stated approximations.** The preview is a mirror, not a re-implementation, and it differs from the export in three named and bounded ways:

1. **The blur kernel.** The export runs three box passes on a downsampled grid (`veil::blur`); the preview uses `ctx.filter = blur(Npx)`, a CSS Gaussian, in `privacyLayer.ts`. `blurSigmaFor` converts between them, which is what makes a 24 px export radius and a 24.5 px CSS sigma the same picture.
2. **The feather.** A highlight's soft edge is not drawn on the stage: `maskDraw.ts` fills a hard-edged path (see `maskDraw.md`). A blur or pixelate's soft edge is drawn, outward like the export's (the whole rect is covered), as a blurred alpha mask rather than the export's linear ramp (see `privacyLayer.md`).
3. **The corner rounding.** The export rounds a rect's corners to whole source and panel pixels; the preview stays in floats; the two agree within one output pixel, which is under the softest feather the inspector allows. This concerns the projection `maskDraws` does, so it applies to highlights and the drag box; a blur or pixelate is never projected.

On the third: `fx_masks::project_rect` quantises twice - the canvas fraction to an integer `FramePoint`, then `coordmap::to_panel` to an integer panel point - because that is the mandated chain the cursor and every click hit already take. `fxFrameGeometry` is the shared float geometry the rest of the preview FX uses and keeps no integers. The residual over the whole pinned table is at most 0.97 px, so the parity assertion for `mn`, `mx` and `r` is `<= 1.0` px while `featherPx`, which never passes through the projection, stays pinned at 1e-3.

**A note on the camera in that table.** The Rust `Camera` centre is in OUTPUT PIXELS and the preview's `cam.cx`/`cy` are PANEL FRACTIONS (`export/preview/preview_track.rs` builds the preview track as `clamp((cam.cx - panel.x) / panel.w, 0, 1)`, which is exactly what `fxFrameGeometry` inverts), so the test converts each Rust pose PER LAYOUT rather than once: panel-fraction 0.5 is output pixel 960 on the full-frame Screen layout but 768 on Presenter, whose panel starts at x 96 and is 1344 wide.

## DEFAULT_BLUR

```ts
export const DEFAULT_BLUR = 0.02;
```

The blur radius a Blur mask takes when it has no `strength` of its own, as a fraction of the RECORDING's height: `privacyPx` multiplies it by the video's height, as `privacy::one` multiplies it by the decoded frame's in the export. Mirrors `edit::effect::DEFAULT_BLUR`. (`maskDraws` still multiplies it by the canvas height into `MaskPx.amountPx`, which nothing draws from any more.)

## DEFAULT_PIXEL

```ts
export const DEFAULT_PIXEL = 0.018;
```

The cell size a Pixelate mask takes with no `strength`, as a fraction of the recording's height. Mirrors `edit::effect::DEFAULT_PIXEL`. *Why it is smaller than the blur default:* a pixel cell reads as coarser than a blur of the same radius, so matching the numbers would make pixelate look much stronger than blur at the same slider position.

## DEFAULT_MASK_ROUNDNESS

```ts
export const DEFAULT_MASK_ROUNDNESS = 0.06;
```

The corner radius with no `roundness`, as a fraction of the rect's SHORT side: the projected rect's for a highlight, the rect in the video's own pixels for a blur or pixelate. Mirrors `edit::effect::DEFAULT_MASK_ROUNDNESS`.

## DEFAULT_MASK_FEATHER

```ts
export const DEFAULT_MASK_FEATHER = 0.01;
```

The soft-edge width with no `feather`, as a fraction of the output height for a highlight and of the recording's height for a blur or pixelate. Mirrors `edit::effect::DEFAULT_MASK_FEATHER`. The preview draws a blur or pixelate's feather (`privacyLayer.ts`) but not a highlight's (approximation 2 above); it carries the number for a highlight anyway so the value the inspector shows is the value the export uses.

## HIDDEN_PANEL_ALPHA

```ts
export const HIDDEN_PANEL_ALPHA = 0.5;
```

The screen-panel alpha below which no mask on that panel is drawn, because the panel itself is not. Mirrors `fx_masks::HIDDEN_PANEL_ALPHA`; see that page for why it is a threshold at the middle of the cross-fade rather than a test against zero. It gates `maskDraws`, so it hides a highlight and the drag box; a blur or pixelate has no such gate here or in the export, since it belongs to the recording and is simply not shown under a hidden panel.

## MaskKindId

```ts
export type MaskKindId = 1 | 2 | 3;
```

The numeric kind a mask travels as: 1 Blur, 2 Pixelate, 3 Highlight. It is the numbering `fx_masks::mask_kind_id` used to send the GPU, which that function has since lost along with the kind field it filled. It stays here because `maskDraws` still returns every kind and `drawMasks` picks the highlights out by `kind === 3`. 0, the old empty-slot marker on the GPU, has no place here because the preview holds a list rather than fixed slots.

## MaskPx

```ts
export interface MaskPx {
  mn: [number, number]; mx: [number, number]; r: number; featherPx: number;
  amountPx: number; dim: number; kind: MaskKindId; alpha: number;
}
```

One mask as this frame draws it, every length in CANVAS PIXELS (the visible canvas, not the half-resolution FX buffer). The mirror of `fx_masks::MaskDraw` with two extra fields that `MaskDraw` lost when only highlights were left in the effects pass: `kind`, which `drawMasks` reads to pick the highlights out, and `amountPx`, the blur radius or cell size in canvas pixels. Nothing draws from `amountPx` now (a blur or pixelate is sized by `privacyPx` in the video's pixels); only `maskPreview.test.ts` reads it. See `fx_masks.md` for the meaning of the shared fields.

## blurSigmaFor

```ts
export function blurSigmaFor(amountPx: number): number
```

The Gaussian sigma that three box passes of radius `round(amountPx)` approximate: `sqrt(((2r + 1)^2 - 1) / 4)`, with `r` floored at one pixel. It is the variance of the three passes `veil::blur` runs, expressed as the CSS sigma `privacyLayer.ts` hands to `ctx.filter`, via `privacyPx`. It used to be the exact twin of `maskdraw::blur_sigma`; that function is gone, because the export runs the box passes themselves and nothing on the Rust side converts a radius to a sigma. `maskPreview.test.ts` pins it at three sample points: radius 1 (`sqrt 2`), 24, and 0, which floors to 1. `privacyPx` never passes it a radius below 1: a blur that rounds to 0 is no blur, and it skips the call.

## maskDraws

```ts
export function maskDraws(effects: EffectRegion[], layout: PreviewLayout | null,
  cam: { cx: number; cy: number; scale: number }, w: number, h: number,
  tMs: number, defaultDim: number): MaskPx[]
```

Every mask live at `tMs`, of ALL kinds, projected and sorted by `(layer, index)`. The mirror of `masks_at`, except that `masks_at` now returns only highlights and this keeps Blur and Pixelate too, for the drag box.

The projection goes through `fxFrameGeometry(w, h, layout, cam, 1)`, whose `mapCanvas` runs `toPanelFrac` and then the panel and camera mapping: the same two steps as `to_panel` then `project`, in floats. **The `1` is the FX scale**, passed deliberately so the result is in visible canvas pixels rather than the half-resolution buffer the FX overlay uses.

All FOUR corners are mapped and their bounding box taken, matching the Rust side; the camera never rotates, so that box IS the projected rectangle. The result is intersected with the panel's own projected rect and dropped if under a pixel in either axis, which is what makes a mask placed on another display draw nothing.

Like `masks_at`, alpha is strictly per region (its own fade ramp, `regionAlpha`, which fades INSIDE the region) and never consults a winner-take-all simulator: two highlights on different parts of the frame must both be drawn. That is not the fade a blur or pixelate takes: `privacy.ts` ramps those OUTSIDE the region.

### Used by

- `src/editor/hooks/stage/compositeFrame.ts` (`drawCompositeFrame`) - once per frame, in the seam between the panels and the cursor, for `drawMasks`, which draws only the highlights.
- `src/editor/stage/mask/useMaskDrag.ts` (`useMaskDrag`) - to place the drag box over the selected mask, of any kind.
