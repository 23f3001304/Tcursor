# src/editor/stage/canvas/cursorLayer.ts

The cursor's own layer of the editor preview, split out of `previewCanvas.ts` so there is a real seam between the panels and the cursor - `drawCompositeFrame` (`hooks/stage/compositeFrame.ts`) calls this right after `drawPreview` returns its `PreviewGeom`, and `drawMasks` (the Highlight masks) and `gradeCanvas` land in the gap between the two calls. A Blur or Pixelate is not in that gap: it was applied to the screen frame before `drawPreview` composited it, so the cursor, like the webcam, is drawn over it. Draws through `drawCursorSprite` (`../cursor/cursorPreview.ts`) at the cursor's zoom-projected position, scaled and clipped to the screen panel exactly as `drawPreview` scales and clips the screen and webcam panels - matching the export, which projects/scales the cursor after its own crop too.

## drawCursorLayer

```ts
export function drawCursorLayer(
  ctx: CanvasRenderingContext2D, w: number, h: number, cam: DrawCam,
  cursor: DrawCursor | null, clicks: ClickSample[], clock: [number, number],
  insetW: number, g: PreviewGeom
): void
```

The cursor blit `drawPreview` used to make, on the far side of the seam: takes the `PreviewGeom` `drawPreview` (`previewCanvas.ts`) returned instead of recomputing the panel rect and crop itself, so it draws against the exact frame the panels - and, once Batch 2 lands, the mask and the grade - actually painted.

### Inputs

- `ctx`, `w`, `h` - the same 2D context and canvas size passed to `drawPreview` for this frame.
- `cam: DrawCam` (`previewCanvas.ts`) - the interpolated camera pose; only `curx`/`cury` are read here, to project the cursor's panel-local position through `g.crop`.
- `cursor: DrawCursor | null` - the cursor inputs, or `null` to skip. *Why:* drawn (Enhanced only) at the zoom-projected cursor position with bounce + motion trail, scaled by the screen panel's own size and clipped to its on-screen rect (see `insetW`) - matching the export, which doesn't scale cursor size with the CAMERA zoom either.
- `clicks: ClickSample[]`, `clock: [number, number]` - the click track, and this frame's clip time and output time (ms). *Why:* passed through to `drawCursorSprite`: the click dip and the shape run on clip time, the trail and the busy animation on output time (ripples themselves are drawn by the backend FX overlay, not here).
- `insetW: number` (fraction of `w`) - `LayoutPresets.inset_w`, the export's fixed reference width for the cursor's scale-down (`cursorset::draw`'s `panel` factor; see `cursorPanel.ts`). *Why:* the caller passes `LayoutPresets.inset_w ?? 1`, a neutral "no shrink" fallback for the brief window before layout presets have loaded, same spirit as `drawPreview`'s `layout: null` inset fallback.
- `g: PreviewGeom` - the geometry `drawPreview` (`previewCanvas.ts`) returned this frame.

### Returns

`void` - draws directly onto `ctx`, or touches it not at all when the early return below fires.

### Implementation

Skip when there is no `cursor`, no video, or a screen at 1% opacity or less. Otherwise build the `CursorPlace` (`../cursor/cursorPreview.md`), the mirror of Rust `cursorset::frame_placement`, and hand it to `drawCursorSprite`:

- `pos` - the cursor's panel-local position, projected through `g.crop`.
- `panel` - `panelFactor(dw / w, insetW)`.
- `clip` - `panelClipRect` of `g.panel` through `g.crop`.
- `alpha` - the screen's own opacity, at most 1. The pointer fades with the screen it points at. It used to vanish at half, in the middle of a fade.
- `capturedScale` - `contentScale(panel, insetW * w, srcW * g.src[2])`, for the recorded pointer. *Why a separate number:* the pack's sprites are made for the output canvas and scale by `panel`, while recorded bitmaps are in the recording's own pixels and shrink with the content. `srcW` is scaled by `g.src[2]` first, as Rust passes `Scene.src.w` into `captured::content_scale`.

### Behaviors

- `never touches ctx with no cursor, no video, or a hidden screen panel`
- `places the sprite at the cursor's projected canvas point`
- `fades with the screen panel (Rust frame_placement)`
