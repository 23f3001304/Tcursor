# src/editor/stage/canvas/previewDraw.ts

The Canvas2D primitives `drawPreview` composites with: the once-per-panel alpha blit, the cover-crop draw and the rounded-rect path. Split back out of `previewCanvas.ts` - they are the drawing vocabulary, not the frame recipe, and every one of them mirrors a specific piece of the export's shader. `drawScreenPanel` at the end (Batch 4 T7) is the one composite draw here rather than a primitive: the screen panel moved out of `drawPreview` whole, so the clip dissolve is one branch inside one function instead of a second copy of the panel. `Frameable` and `frameSize` let that panel draw either the screen `<video>` or the canvas `applyPrivacy` (`../mask/privacyLayer.ts`) returns when a Blur or Pixelate is live, without the panel code knowing which it got.

## bright

```ts
export const bright = (light: number): string
```

The canvas filter that makes everything drawn while it is on that bright. It multiplies and stops at white, as the export does; `none` for 1.

## paintPanel

```ts
function paintPanel(target: CanvasRenderingContext2D, alpha: number, scratch: HTMLCanvasElement,
  w: number, h: number, draw: (c: CanvasRenderingContext2D) => void): void
```

Composites one panel ONCE at `alpha`, the way the export's shader does - a single `mix(color, panel, cov * panel_a)` per panel (`gpu/shader.wgsl`).

**The bug it fixes.** Setting `globalAlpha` and then drawing a panel's own layers straight onto the target composites EACH of them separately. The screen panel once drew a black backing and then the video over it; at `alpha 0.5` that came out as `0.5*video + 0.25*bg + 0.25*black`, so every layout cross-fade visibly DARKENED its panels, worst at the middle of the fade - something the export, with one `mix` per panel, never does. The webcam PiP had the same shape of problem across its video and ring.

Painting those layers into a scratch canvas and blitting it once reproduces the shader's result.

`alpha >= 0.999` - the overwhelmingly common case - takes the direct path and never touches `scratch`, so the extra full-canvas buffer only costs anything on frames where a transition is actually running. A `scratch` canvas that yields no 2D context falls back to drawing direct: an undimmed panel beats no panel.

### Notes

- Private helpers in this file: `paintPanel` (above), `coverDraw` (centre-crop cover fit) and `roundRect` (rounded-rect path).
- The FX overlay (spotlight + click ripples) is rendered separately by the backend (`preview_fx.rs`, via `fxOverlay.ts`/`useCompositeLoop.ts`) and blitted on top after this function returns - it is not part of `drawPreview`.
- The cursor type (`DrawCursor`) is documented in `cursorPreview.ts`, where it's actually defined.
- The cursor's panel scale/clip math (`panelFactor`/`panelClipRect`/`contentScale`) is documented in `cursorPanel.ts`, where it's actually defined - pulled out as pure functions so this exact export mirror is unit-tested directly.

## paintPanel

```ts
export function paintPanel(target: CanvasRenderingContext2D, alpha: number, scratch: HTMLCanvasElement,
  w: number, h: number, draw: (c: CanvasRenderingContext2D) => void)
```

Composite one panel ONCE at `alpha`, the way the export's shader does - a single `mix(color, panel, cov * panel_a)` per panel (`gpu/shader.wgsl`).

*Why the scratch layer:* setting `globalAlpha` and then drawing the panel's own layers straight onto `target` composites EACH of them separately, so a backing and the video both land at `alpha` and a panel at alpha 0.5 came out as `0.5*video + 0.25*bg + 0.25*black` - visibly dark through every layout cross-fade, worst at the middle of it, which the export never does. Painting them into a scratch layer and blitting that once is the picture the shader produces.

Opaque is the overwhelmingly common case and takes the direct path, so the extra full-canvas buffer is only touched on frames a transition is actually running. A missing 2D context falls back to the direct path: an undimmed panel beats no panel.

## coverDraw

```ts
export function coverDraw(ctx: CanvasRenderingContext2D, img: CanvasImageSource, sw: number, sh: number,
  dx: number, dy: number, dw: number, dh: number)
```

Draw `img` to cover the dest rect, centre-cropping the source to the dest aspect. The webcam PiP's framing, mirroring the export's `compositor::cover_rect` / `shader.wgsl`'s `cover_uv`.

## roundRect

```ts
export function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number)
```

Trace a rounded-rect path (radius clamped to half the shorter side), for the fill, clip and stroke of every panel.

## drawRing

```ts
export function drawRing(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number,
  r: number, ringPx: number, [red, green, blue]: [number, number, number]): void
```

The webcam's ring: full colour at the edge of the panel, fading to nothing `ringPx` further in, the band of the export's shader (`composite.wgsl`: `clamp((ring + d) / max(ring, 1), 0, 1)`). It used to be a solid stroke, twice as heavy as the export's.

The panel's own outline is stroked at most `RING_STEPS` (12) times, each stroke narrower than the last, with a clip to the panel that keeps the inner half. The opacity of each is the one that brings the layers under it to the band's value at that depth, so the error is at most half a step (4%). Strokes and not pixels, because this runs on every frame.

- `is full at the edge of the panel and fades to nothing at its own width`
- `stays inside the panel and costs a dozen strokes at most`
- `draws nothing for a ring of no width`

## ScreenPanelGeom

```ts
export interface ScreenPanelGeom {
  dx: number; dy: number; dw: number; dh: number; r: number;
  w: number; h: number; alpha: number; src: [number, number, number, number];
}
```

Everything the screen panel needs for one frame, in one value: the panel rect and corner radius in canvas pixels, the canvas size `paintPanel`'s scratch layer is sized to, the layout's interpolated `screenAlpha`, and `src`, the active source span as a fraction of the RECORDED canvas. It is a struct rather than nine parameters because `drawPreview` resolves all nine in one place and hands them straight over.

## Frameable

```ts
export type Frameable = HTMLVideoElement | HTMLCanvasElement;
```

Something the screen panel can draw a frame from and `frameSize` can measure: the screen `<video>` itself, or the canvas `applyPrivacy` returns in its place when a privacy mask is live (`../mask/privacyLayer.ts`, which hands back the `<video>` untouched when none is). A union of the two rather than `CanvasImageSource`, because the panel needs a size and the two get it differently.

## frameSize

```ts
export function frameSize(src: Frameable): [number, number]
```

The width and height of a frame: `[videoWidth, videoHeight]` when `src` has a `videoWidth` (a `<video>`), else `[width, height]` (a canvas). A `<video>` with nothing decoded yet reports 0 by 0, so the `vw > 0 && vh > 0` guards that callers make mean "there is a frame" for either kind.

Used by `drawScreenPanel` and `drawPreview` for the source dimensions the crop and `PreviewGeom.hasVideo` are computed from, and by `applyPrivacy` to size its work canvas.

## ScreenMix

```ts
export interface ScreenMix { video: Frameable; alpha: number }
```

The clip dissolve for one frame: the OUTGOING clip's frame - the second hidden `<video>`, parked on the outgoing clip's tail, or the canvas `applyPrivacy` drew its masked copy into while a privacy mask is live - and the INCOMING clip's weight. `null` is the ordinary case and the one every document without a clip transition takes.

## drawScreenPanel

```ts
export function drawScreenPanel(octx: CanvasRenderingContext2D, layer: HTMLCanvasElement,
  g: ScreenPanelGeom, screen: Frameable, mix: ScreenMix | null, light = 1)
```

The screen panel's own draw, lifted out of `drawPreview` (Batch 4 T7) so the dissolve has somewhere to live: the frame through the source span's crop, clipped to the rounded rect, once through `paintPanel`. `screen` is the current clip's frame, a `<video>` or a privacy-masked canvas (`Frameable`); the crop is a fraction of its own `frameSize`, so a canvas at the video's native size crops identically. Two guards come first (`frameSize` above zero on both axes, `alpha` at least 0.004).

**The dissolve.** With a `mix` whose frame has decoded (`frameSize(mix.video)[0] > 0`), the OUTGOING frame is drawn first at full alpha and the incoming one over it at `mix.alpha`, both through the same source rect and into the same destination rect, inside the same clip. That is `alpha * cur + (1 - alpha) * prev` within the panel, which is exactly what `screen_mix::blend_into` computes on the nv12 planes in the export. Only the SCREEN plane dissolves, matching the export, where the webcam panel and the background are untouched at a clip boundary. A `mix` whose frame has not decoded yet draws the incoming frame alone at full alpha, which is the pre-dissolve picture rather than a black flash.

Both frames are the same size - both elements carry the one screen proxy, and a privacy canvas is made at its source's native size - so `vw`/`vh` read off the incoming frame serve the outgoing one correctly too.
