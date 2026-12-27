# src/editor/hooks/stage/compositeFrame.ts

Paints one frame of the preview. When the engine has a picture for the moment, that is all that is drawn; the rest of this file is the stage's own drawing for when it has not. The loop (`useCompositeLoop.ts`) owns the clock and the video elements; this file owns the picture, and everything it needs comes in as an argument.

The order is the order of the export (`FrameRenderer::render_at`), which is the reference: the recording with its blurred parts, background and camera on the canvas; the highlights; the colour look; the effects and the words (`drawOverlays`); the pointer on top of everything.

## FrameScratch

```ts
export interface FrameScratch {
  fxOverlayImgRef, fxSeparableRef, fxInflightRef, fxLastTRef, fxWantRef,
  offscreenRef, layerRef, privacyRef, tiltRef
}
```

The draw's persistent state across ticks, as plain `{ current }` boxes so `fxRequestTick` (which takes `RefObject`s) can be handed a subset of it unchanged. Two scratch canvases: `offscreenRef` holds the background+screen base the zoom crop reads a sub-rect of, and `layerRef` is the separate buffer `paintPanel` (`../../stage/canvas/previewDraw.md`) uses to composite a part-transparent panel in one blit - they must not be the same canvas, since the panel draws INTO the base. `privacyRef` holds the privacy layer's five canvases (`PrivacyCanvases`: `work`, `workMix`, `tmp`, `aux`, `stage`, from `../../stage/mask/privacyLayer.ts`), created lazily on the first tick like the two above. `tiltRef` is the cursor's motion-tilt filter, advanced once per painted tick and reset by the loop on a discontinuous jump. The five `fx*` refs are the overlay request's cache key, its in-flight gate and the decoded image it landed.

## newFrameScratch

```ts
export function newFrameScratch(): FrameScratch
```

One fresh scratch object. Called once per `useCompositeLoop` (through `useRef`), never per frame - the whole point of the object is that it outlives the tick.

## viewAt

```ts
export function viewAt(r: CompositeLoopRefs, tOut: number, w: number, h: number): MaskFrame
```

Where the camera and both panels are at `tOut`. Normally the zoom track, the layout with its blends, and the webcam's own moves. While a layout is arranged by hand (`arrangeSegRef` set) it is that layout alone, unzoomed: the handles are placed on exactly those rects, so nothing else may move the picture.

## drawCompositeFrame

```ts
export function drawCompositeFrame(
  ctx: CanvasRenderingContext2D, c: HTMLCanvasElement, sv: HTMLVideoElement,
  r: CompositeLoopRefs, s: FrameScratch,
  play: boolean, t: number, tOut: number, dtOut: number,
): void
```

Paints one frame. `t` is the clock of the recording and `tOut` that of the finished video (`useCompositeLoop.md` explains why there are two). `dtOut` is how far `tOut` moved since the last painted frame, `0` across a jump. A frame that throws is logged in development only, so one bad frame never stops the loop.

0. **The engine's picture.** `r.pictureRef.current(play, tOut)` (`engine/useEnginePicture.md`). If it gives one, it is drawn over the canvas and the frame is done.
1. **Where everything is.** `viewAt` gives the camera and the panels at `tOut`. A camera being dragged wins over its keyframes, and those win over the layout (`../../stage/camera/frameCam.md`).
2. **The cursor.** Its settings, pictures and trail (`r.trailRef`) are gathered and its tilt moves on one step (`tiltFromCam`). The tilt is worked out exactly once per frame, which is why its state lives in the scratch object.
3. **Blur and Pixelate** are applied to the recording before it is placed (`applyPrivacy`). So the camera bubble is never blurred, and a zoom magnifies the blurred part with the rest. In a dissolve between two clips the outgoing picture is frozen at `prevOutMs` and keeps the masks of that moment. With the masks of `tOut`, a hidden part would show through once its range had ended.
4. **The picture.** `drawPreview` draws background, recording and camera, with the dissolve when there is one. `drawMasks` then draws the highlights and `gradeCanvas` applies the colour look, so both cover the whole picture and neither touches the words or the pointer.
5. **Effects and words.** `drawOverlays` (`../../stage/fx/overlayDraw.md`).
6. **The pointer.** `drawCursorLayer`, placed with the geometry `drawPreview` returned. Without a drawing context there is no geometry and no pointer.

### Notes

- Owns TWO scratch canvases for `drawPreview`, both lazily created and reused for the life of the loop: `offscreenRef` holds the background+screen base the zoom crop reads a sub-rect of, and `layerRef` is the separate buffer `paintPanel` (`stage/canvas/previewCanvas.md`) uses to composite a part-transparent panel in one blit. They must not be the same canvas - the panel draws INTO the base. It also owns the privacy layer's five (`privacyRef`), which `applyPrivacy` draws through and `drawPreview` never sees.
- The throttle/downscale rationale for the FX-overlay request, the spotlight-fade-at-blit-time fix, the FX coordinate mapping, and the `camRect`/`layoutAt` threshold gap all now live in `../../stage/fx/overlayDraw.md`, next to the code that does them.

### Behaviours

`compositeFrame.test.ts`:

- `draws in the order of the export, with the pointer over everything else`
- `shows an arranged layout exactly where its handles are: no zoom, transition or camera move`
- `goes back to the zoom, the transition and the camera move afterwards`
