# src/editor/stage/mask/privacyLayer.ts

Applies the live Blur and Pixelate masks to the screen frame BEFORE the preview composites it: the canvas-side twin of `export/fx/mask/veil.rs`. `applyPrivacy` takes the screen `<video>` and the masks `privacyAt` resolved, and hands back something `drawPreview` can draw in its place.

**Why the masks go on the frame and not on the finished canvas.** This is the export's design, and the preview has to look like the export. The old `drawMasks` blurred whatever was already on the stage canvas, so it blurred the webcam bubble along with the recording, and its strength was fixed in canvas pixels, so a zoom weakened it. Applied to the frame, the mask is part of the recording: the webcam, the cursor, the text, the captions and the highlights are drawn over it, and the zoom crop magnifies it with the content. The fade changes the blur radius or the pixel cell (`privacy.ts`), not an opacity.

**The stated approximations.** A 2D canvas has no box-blur pass and no exact cell average, so the preview reaches the same look through browser primitives, and differs from `veil.rs` in these bounded ways:

1. **The kernel.** A CSS Gaussian at `blurSigmaFor(radius)` against three box passes on a downsampled grid. Same variance, not the same kernel.
2. **The soft edge.** Outward like the export's (`1 - sd / feather`: 1 on the outline, 0 one feather outside it), but Gaussian where the export's is a straight ramp. The staged, blurred copy is multiplied by the rounded rect GROWN by `featherPx / 2` on every side (radius `r + featherPx / 2`), filled through a Gaussian blur of sigma `featherPx * 0.3125`. The grown shape's edge is half a feather outside the outline, where the blurred edge is at 50 percent, the same as the export's ramp there; and the 10 to 90 percent width matches, because `0.3125` is `0.8 / 2.56` (a Gaussian edge rises from 10 to 90 percent over about 2.56 sigma, the export's ramp over 0.8 of its width). The tails differ. Measured in headless Chromium, the Gaussian is about 0.96 at the outline and about 0.07 one feather outside it, where the export is exactly 1 and 0, so the last pixel or two inside the rect keep up to about 4 percent of the sharp picture.
3. **The cell average.** `imageSmoothingQuality = "high"` downscales to one pixel per cell with a filter the browser chooses, against the exact mean of the cell's samples.
4. **The frame's edge.** A stretched-edge margin (see `blurInto`) and a stretched-edge cell grid (see `pixelateInto`) against the export's truncated mean and its cell averages over the samples that exist. Stretching weights the edge pixel more heavily, and the browser's downscale leaves the outermost cells of the staged grid a few percent transparent (measured in headless Chromium, 92 to 96 percent opaque), so a border cell can show a few percent of the sharp picture.
5. **The resolution.** The preview's frame is a proxy smaller than the recording. Lengths are fractions of the frame's height, so the proportions are the same, but the radius rounds to whole pixels of a different grid.

**The paused exact frame is the truth.** `useExactFrame` stamps the export's own frame over the canvas when the playhead is parked, so the difference is only visible while playing or scrubbing.

## PrivacyCanvases

```ts
export interface PrivacyCanvases {
  work: HTMLCanvasElement;
  workMix: HTMLCanvasElement;
  tmp: HTMLCanvasElement;
  aux: HTMLCanvasElement;
  stage: HTMLCanvasElement;
}
```

The five scratch canvases the layer draws through, owned by the caller and reused for the life of the loop.

- `work` - the masked copy of the current clip's frame, which is what `applyPrivacy` returns for `sv`.
- `workMix` - the masked copy of the outgoing clip's frame (the second hidden `<video>`) during a clip dissolve. *Why a second one:* `drawScreenPanel` draws both frames in one call, so both results must exist at once.
- `tmp` - the staging canvas one mask is drawn in, sized to that mask's region.
- `aux` - the canvas pixelate downsamples into, one pixel per cell.
- `stage` - the canvas pixelate assembles its WHOLE cell grid in before downsampling, sized to the grid rounded up, which can be larger than the region and than the frame.

`tmp`, `aux` and `stage` are shared by every mask and by both frames, because each mask finishes with them before the next begins.

## newPrivacyCanvases

```ts
export function newPrivacyCanvases(): PrivacyCanvases
```

Five fresh, empty canvases. Called once, lazily, by `drawCompositeFrame` (`s.privacyRef.current ??= newPrivacyCanvases()`), so a project with no privacy mask allocates them on its first tick and never again.

## applyPrivacy

```ts
export function applyPrivacy(src: Frameable, masks: PrivacyMask[], work: HTMLCanvasElement, pc: PrivacyCanvases): Frameable
```

Returns a frame with every mask applied.

### Inputs

- `src` - the screen frame, a `<video>` or a canvas (`Frameable`, `previewDraw.ts`).
- `masks` - `privacyAt`'s list for THIS frame's moment, in layer order: `compositeFrame.ts` resolves it at `tOut` for the current video and at `cm.prevOutMs` for the outgoing one, so each frame is masked with what was live when its picture was taken.
- `work` - which of `pc`'s two work canvases to draw the result into: `pc.work` for the current frame, `pc.workMix` for the dissolve's outgoing one.
- `pc` - the scratch canvases.

### Returns

**`src` itself, untouched,** when there is nothing to do: no masks, a frame with no size yet, or a `work` canvas that gives no 2D context. Otherwise `work`, at the frame's own native size, holding a copy of the frame with each mask applied. The result is good until the next call with the same `work`, which overwrites it, so the caller draws it in the same tick.

*Why the same object comes back when nothing is live:* a project with no privacy mask draws the `<video>` exactly as it did before this layer existed and touches no canvas. *Why the result is at the frame's native size:* `drawScreenPanel` crops by fractions of the frame's own `frameSize`, so a canvas the same size crops identically and the panel code does not change.

### Implementation

1. `frameSize(src)` gives `vw` and `vh`; return `src` if there are no masks or no size.
2. Size `work` (`sized`) and draw `src` into it at native size. A decoded video frame is opaque and covers the whole canvas, so `work` needs no clear.
3. For each mask, `privacyPx(m, vw, vh)` converts it to pixels; a mask that comes back `null`, or is a blur with no sigma, is skipped; the rest go through `veil`, in order, each drawing onto `work` as the previous one left it. As in the export, overlapping masks compound.

### Used by

- `src/editor/hooks/stage/compositeFrame.ts` (`drawCompositeFrame`) - once per tick on the screen `<video>` before `drawPreview`, and a second time on the outgoing clip's frame while a clip dissolve is live.

## sized

```ts
function sized(c: HTMLCanvasElement, w: number, h: number): CanvasRenderingContext2D | null
```

Resizes `c` only when its size differs and returns its 2D context. *Why the guard:* assigning `width` or `height` reallocates and clears a canvas even when the value is unchanged, which would happen on every frame otherwise.

## veil

```ts
function veil(wctx: CanvasRenderingContext2D, work: HTMLCanvasElement, pc: PrivacyCanvases,
  p: PrivacyPx, vw: number, vh: number): void
```

Applies one mask to `work`.

1. **The region:** the mask's rect grown by `reach = (cell for a pixelate, ceil(3 * sigma) for a blur) + featherPx + 1`, clamped to the frame, as `[x0, y0, x1, y1]`. The blur's `3 * sigma` is how far a Gaussian reads; the pixelate's one cell keeps the cells at the rect's edge whole; the feather term is the WHOLE `featherPx`, because the soft edge lies wholly outside the rect and reaches a full feather beyond it. An edge that `privacyPx` pushed past the frame simply clamps here.
2. **The margin:** `pad = ceil(3 * sigma)` for a blur, 0 for a pixelate. It is extra room around the region in the staging canvas, used only where the region touches the frame's edge.
3. **Stage:** `tmp` is sized to the region plus the margin (`sized`) and cleared. An empty region returns.
4. **Effect:** `pixelateInto` or `blurInto` draws the changed picture into `tmp`.
5. **Soft edge:** `destination-in` compositing multiplies `tmp` by a rounded rect (`roundRect`, `previewDraw.ts`) grown by `featherPx / 2` on every side, with radius `r + featherPx / 2`, filled through `blur(featherPx * 0.3125)` when `featherPx` is above half a pixel and unblurred otherwise. The grown edge, blurred, is at 50 percent half a feather outside the outline, so coverage falls from about 1 at the outline to about 0 one feather out. Where the shape is transparent `tmp` becomes transparent, so only the area under the mask survives.
6. **Write back:** `tmp` is drawn onto `work` at `(x0 - pad, y0 - pad)` with ordinary compositing, so its partly transparent edge blends the changed picture over the original by the soft edge's coverage, as `veil::blend` does with `Cover::at` in the export.

## blurInto

```ts
function blurInto(tctx: CanvasRenderingContext2D, work: HTMLCanvasElement, tmp: HTMLCanvasElement,
  sigma: number, [x0, y0, w, h]: [number, number, number, number], pad: number,
  [atRight, atBottom]: [boolean, boolean]): void
```

Draws the blurred region into the staging canvas.

1. Copy the region from `work` into the middle of `tmp`, at `(pad, pad)`.
2. Where the region touches the frame's edge - `x0 === 0`, `atRight`, `y0 === 0`, `atBottom` - stretch that edge's one-pixel column or row across the margin. The left and right strips are done first and the top and bottom strips span the full width, so the corners fill too.
3. Blur `tmp` onto itself: `globalCompositeOperation = "copy"` and `filter = blur(sigma px)`.

*Why the stretch:* a CSS blur treats everything beyond the canvas as transparent, so at the frame's edge the blurred layer would fade toward transparent and let the sharp picture underneath show through, a band of weaker redaction along the edge. The export's `box_pass` divides by the samples it actually has, giving the mean of what exists; repeating the edge pixels into the margin is a stand-in for that, not the same arithmetic (it weights the edge pixel more heavily than a truncated mean does, which only shows on a detailed picture right at the frame's edge). Checked in headless Chromium on one-pixel stripes: without the stretch the blurred layer's alpha at the frame's edge column was 143 of 255, with it 252. Where the region does not touch the frame's edge the region itself already holds `3 * sigma` of real picture around the rect (`reach` in `veil`), so the margin stays clear.

## pixelateInto

```ts
function pixelateInto(tctx: CanvasRenderingContext2D, work: HTMLCanvasElement, pc: PrivacyCanvases,
  p: PrivacyPx, [x0, y0, w, h]: [number, number, number, number], [vw, vh]: [number, number]): void
```

Draws the pixelated region into the staging canvas.

1. The grid is anchored at the mask's corner `p.mn`, with `p.cell` as its edge. `(gx, gy)` is the grid line at or before the region's top-left corner, and `nx` by `ny` the cells needed to cover the region from there. The whole grid is `gw` by `gh` pixels, `nx * cell` and `ny * cell` rounded up.
2. **Stage the whole grid.** `pc.stage` is sized `gw` by `gh` and cleared. The part of the grid that lies inside the frame is copied from `work` one to one. Any part that hangs off the frame is filled by stretching the frame's edge column or row across it: the left and right strips first, then the top and bottom strips across the full width, so the corners fill too.
3. `pc.aux` is sized `nx` by `ny`, and the WHOLE stage is drawn into it with `imageSmoothingEnabled` and `imageSmoothingQuality = "high"`: a downscale to one pixel per cell, which is a cell average.
4. `pc.aux` is drawn back into `tmp` at `(gx - x0, gy - y0)`, `nx * cell` by `ny * cell`, with smoothing OFF, so each pixel of `aux` becomes a hard square.

*Why stage the grid instead of downscaling straight from `work`:* the grid often hangs off the frame - an edge on the frame's border is anchored `r + featherPx + 1` past it (`privacyPx`), so the first row and column of cells are partial. Drawing from `work` with a source rectangle that hangs off it makes the browser clip the rectangle and shrink the destination in proportion, and a cell with only a small part of its width or height in the frame shrinks to nothing. Checked in headless Chromium: a 10 px cell with 2 px in the frame came out as a fully transparent pixel, so nothing was drawn for it and that cell stayed SHARP; one with 6 px in the frame came out opaque. Reading from a canvas that holds the whole grid keeps the source rectangle inside the source, and the stretched strips give the off-frame part something to average.

*Why the corner and not the frame's origin:* the cells then move with the rectangle while it is dragged, as in the export (`veil::pixelate`). Sampling down with smoothing is what averages each cell; drawing up without it is what keeps the cell edges crisp.
