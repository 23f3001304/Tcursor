# src/editor/hooks/stage/fxRequestTick.ts

Asks the backend for the overlay picture (the spotlight, and the click styles the preview does not draw itself) when something it shows has changed and no request is on its way. At most one request per `FX_BUCKET_MS` (40 ms): each one is a full round trip with a picture to decode, and asking on every frame made the preview stutter.

## FxRequestRefs

```ts
export interface FxRequestRefs { fxLastTRef, fxWantRef, fxInflightRef, fxOverlayImgRef, fxSeparableRef, dirtyRef }
```

The loop's latches: the last key actually applied, the key wanted on the most recent tick (so a late response can tell it is stale), whether a request is in flight, the cached image, and whether that image may be faded client-side (`spotAlphaPlan`'s separable path).

## FxRequestTick

```ts
export interface FxRequestTick { frameLayout, fxW, fxH, screenScale, mapFn, cpos, resolvedSpot, plan, cf, clicks, clock }
```

Everything the tick already worked out that the request needs. `clock` is this moment on the clock of the recording and on that of the finished video. The ripples follow the first, because clicks are timed on the recording. The spotlight's own movement follows the second.

`mapFn` is a CANVAS point (0..1 of the recorded frame) to FX-render px - `fxFrameGeometry`'s `mapCanvas`. It is only ever applied to `ClickSample` positions, which are canvas fractions; the cursor point arrives already projected as `cpos`.

## fxRequestTick

```ts
export function fxRequestTick(refs: FxRequestRefs, p: FxRequestTick): void
```

Key = time bucket + cursor cell + spotlight params + (for an unmirrored style) the click list + the FX settings + the camera rect. A resolved response, even a definite "nothing active" `null`, latches the key so the loop stops re-requesting until it changes; only a rejected request stays retryable; a response whose key the loop has already moved past is dropped unlatched. Once the new picture has decoded, or there is none, it sets `dirtyRef` so a paused frame is painted again.
