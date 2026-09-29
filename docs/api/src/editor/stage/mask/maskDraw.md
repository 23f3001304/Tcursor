# src/editor/stage/mask/maskDraw.ts

Paints the Highlight masks `maskPreview::maskDraws` projected onto the stage's own 2D canvas, in the seam between the panels and the cursor sprite. It draws nothing else: Blur and Pixelate are applied to the screen frame before it is composited (`privacyLayer.ts`), so by the time this runs they are already in the picture. The export's equivalents are `fx_mask.wgsl` on the GPU and `maskdraw.rs` on the CPU; this is a third implementation because a 2D canvas has neither, and it reaches the look through a canvas fill instead.

This file used to draw all three kinds, with a blur that re-read the stage canvas through `ctx.filter` and a pixelate that resampled it. That blurred the webcam bubble along with the recording and fixed its strength in canvas pixels, so both moved into `privacyLayer.ts`, which works on the recording itself like the export does.

## drawMasks

```ts
export function drawMasks(ctx: CanvasRenderingContext2D, c: HTMLCanvasElement, masks: MaskPx[]): void
```

Draws each highlight in order, skipping any at alpha 0 and any mask whose `kind` is not 3 (Highlight). `maskDraws` still returns Blur and Pixelate masks, because the stage's drag box (`useMaskDrag`) places itself from it for a selected mask of any kind, so this is where they are left out of the drawing. `c` is the canvas `ctx` belongs to, passed explicitly for its size, which the highlight's fill covers.

### The highlight

The one kind drawn here. It traces the mask's rounded rect through `roundRect` FIRST, then adds a rect over the whole canvas with `ctx.rect` to the same path, and fills with the `evenodd` rule at `rgba(0, 0, 0, dim * alpha)`. The rounded rect is then a hole in the full-canvas rect, so only the OUTSIDE is darkened. A black fill at alpha `a` multiplies what is under it by `1 - a`, the same `1 - dim * alpha` the export multiplies by outside a highlight.

*Why the order matters:* `roundRect` (`previewDraw.ts`) begins with `ctx.beginPath()`, which empties the current path, so anything added before it is discarded. The full-canvas rect used to be added first, which left only the rounded rect in the path and darkened the INSIDE of the highlight instead of the outside, the inverse of the export. It went unseen while the playhead was parked, because `useExactFrame` then stamps the export's own frame over the canvas. With the order as it is now, a flat 200 canvas and a highlight of `dim` 0.6 come out 200 inside and 80 outside (checked in headless Chromium on the two functions copied verbatim, and in Edge when the order was fixed).

### The stated approximations

Two, both differences of the drawing from `maskdraw.rs`:

1. **No feather.** The rect is a hard-edged path. `MaskPx.featherPx` is carried but not drawn, so a soft-edged highlight reads as hard-edged on the live stage.
2. **The fade's inside.** In the export the highlight's coverage carries `alpha`, so part way through a fade the rect's own inside is dimmed slightly too, by `dim * alpha * (1 - alpha)` (`maskdraw.md`). The preview's fill has no such term.

**The paused exact frame is the truth.** `useExactFrame` stamps the real rendered frame over the canvas when the playhead is parked, so the feather and the export's exact fade are visible there. That has been the standing visual gate since 2026-09-14, and it is why these approximations are acceptable on the live scrub.

Overlapping highlights compose the same way on both sides: each is a multiply of whatever is already there, so two stack. The difference this page used to describe, where overlapping BLURS read a running canvas in the preview and a one-time snapshot in the export, went with the blurs.

### Used by

- `src/editor/hooks/stage/compositeFrame.ts` (`drawCompositeFrame`) - the one call site, after the panels and before the cursor.
