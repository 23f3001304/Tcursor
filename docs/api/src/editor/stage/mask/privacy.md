# src/editor/stage/mask/privacy.ts

The preview's twin of `export/fx/mask/privacy.rs`: which Blur and Pixelate regions are live at an instant, how strong each one is, and how large that is in the video's own pixels. It only decides; `privacyLayer.ts` draws.

**Why this is not `maskPreview.ts`.** `maskDraws` projects a mask through the layout and the camera to canvas pixels. A privacy mask is not placed that way: like the export's, it is applied to the recording itself, before the panels are composited and before any zoom, so its rect is a fraction of the video and never goes through `fxFrameGeometry`. Everything here is therefore in fractions of the video until the last function, which converts to the pixels of whatever frame is being drawn.

**The same numbers as Rust.** `privacyStrength` is `strength_at`, `privacyAt` is `privacy_at` without the size and with the strength clamp, and `privacyPx` does what `privacy::one` and `veil::blur` do to a length, including pushing an edge on the frame's border past it. `privacy.test.ts` pins the same eleven strength rows as `privacy_tests.rs`. The fades ramp OUTSIDE the region (up before `start_ms`, down after `end_ms`) and the ramp changes the blur radius or the pixel cell, never an opacity; `privacy.md` in the Rust tree gives the reasons, which are the same here.

## PrivacyMask

```ts
export interface PrivacyMask {
  rect: [number, number, number, number];
  pixelate: boolean;
  strength: number;
  k: number;
  roundness: number;
  feather: number;
}
```

One privacy mask at one instant, in fractions of the video.

- `rect` - `[x0, y0, x1, y1]`, the two CORNERS as fractions of the recording, each clamped to 0..1. This is not the `[x, y, w, h]` the document stores: `one` has already added the size to the origin.
- `pixelate` - `true` for a Pixelate region.
- `strength` - the full-strength amount as a fraction of the video's height: the region's `strength`, or `DEFAULT_PIXEL` / `DEFAULT_BLUR`, clamped to 0.002..0.12, the numbers of Rust's `STRENGTH_RANGE`.
- `k` - the ramp factor from `privacyStrength`, greater than 0 by construction (`one` drops a mask at 0).
- `roundness` - the corner radius as a fraction of the rect's short side, 0 to 0.5.
- `feather` - the soft-edge width as a fraction of the video's height, at least 0.

*Why fractions and not pixels:* `privacyAt` is called with a time and nothing else, before any frame is in hand. The preview's screen video is a proxy of a different size from the recording, and it is `applyPrivacy` that knows a frame's `videoWidth` and `videoHeight`, so the conversion waits for it.

## PrivacyPx

```ts
export interface PrivacyPx {
  mn: [number, number];
  mx: [number, number];
  r: number;
  featherPx: number;
  sigma: number;
  cell: number;
  pixelate: boolean;
}
```

A `PrivacyMask` in the pixels of one frame, ready to draw.

- `mn`, `mx` - the rect's corners in the frame's pixels. An edge within a pixel of the frame's border is pushed PAST it by `r + featherPx + 1`, so like the export's they can lie outside the frame.
- `r` - the corner radius, `short * roundness`, from the in-frame rect before any edge is pushed.
- `featherPx` - `height * feather`, the width of the soft edge, which lies wholly OUTSIDE the rect.
- `sigma` - the CSS Gaussian sigma of the blur (`blurSigmaFor(radius)`), or 0 for a pixelate and for a blur whose radius rounds below one pixel, which draws nothing.
- `cell` - the pixel cell's edge; read only when `pixelate` is set.
- `pixelate` - carried through so the drawer branches on the pixels alone.

## privacyStrength

```ts
export function privacyStrength(e: EffectRegion, ms: number): number
```

The mirror of `strength_at`: 1 from `start_ms` up to but not including `end_ms`; before `start_ms`, `1 - (start_ms - ms) / fade_in_ms` clamped to 0..1; from `end_ms`, `1 - (ms - end_ms) / fade_out_ms` clamped; and 0 outside the region for a fade of 0 ms, which is a hard cut.

*Why it is not `regionAlpha` in `maskPreview.ts`:* that one fades INSIDE the region and still serves the highlight and the drag box. A redaction must be at full strength for the whole region the user marked.

### Behaviors

- `privacyStrength mirrors strength_at` (`is full for the whole region and ramps only outside it`) - a region `[1000, 3000)` with fades of 200 and 400 ms gives 0, 0, 0, 0.5, 1, 1, 1, 1, 0.5, 0, 0 at 0, 799, 800, 900, 1000, 2000, 2999, 3000, 3200, 3400 and 9000 - the rows `strength_is_full_inside_the_region_and_ramps_outside_it` pins on the Rust side.
- `cuts hard at the region bounds when the fades are zero` - 0, 1, 1, 0 at 999, 1000, 2999, 3000.

## privacyAt

```ts
export function privacyAt(effects: EffectRegion[], ms: number): PrivacyMask[]
```

Every privacy mask live at output time `ms` (the same clock `privacy_at`'s `t` is), sorted by `(layer, index)`. `ms` is the moment of the picture being masked: `compositeFrame.ts` asks for `tOut` for the current video and for the clip dissolve's `prevOutMs` for the outgoing one, as `composite_at` does for its layers.

Keeps the regions of kind `"blur"` or `"pixelate"` that have a `rect`, sorts them by layer with the array index breaking ties, and passes each through `one` with its `privacyStrength`, dropping the ones `one` answers `null` for. A Spotlight, a Highlight and a rectless Blur are not privacy masks.

### Behaviors

- `keeps blur and pixelate with a rect, in layer order` - a Blur on layer 1 and a Pixelate on layer 0 come back pixelate first, and the Blur's stored `[0.1, 0.2, 0.3, 0.4]` comes back as the corners `[0.1, 0.2, 0.4, 0.6]` (the test reads `x0` and `y1`).
- `clamps a rect hanging off the frame and drops a mask outside its ramp` - a rect past the right and bottom edge ends at exactly 1, and at 700 ms, before the ramp starts, there is no mask.
- `privacyAt strength` (`clamps a hand-edited strength to the ops range, as the export does`) - a `strength` of 1e16 comes back as 0.12 and one of -3 as 0.002.

### Used by

- `src/editor/hooks/stage/compositeFrame.ts` (`drawCompositeFrame`) - once per tick for the current video, at `tOut`, and once more during a clip dissolve for the outgoing video, at `cm.prevOutMs`.

## one

```ts
function one(e: EffectRegion, k: number): PrivacyMask | null
```

Builds one `PrivacyMask`. Returns `null` when the region has no rect, when `k` is 0 or less, or when the clamped rect has no area (`rect[2] <= rect[0]` or `rect[3] <= rect[1]`). The size-in-pixels check the Rust side makes - a short side under one pixel - happens later, in `privacyPx`, once there are pixels.

The rect is turned from `[x, y, w, h]` into corners and clamped to the frame, so a region hanging over an edge is cut to it. `strength` defaults by kind (`DEFAULT_PIXEL` 0.018 for a Pixelate, `DEFAULT_BLUR` 0.020 for a Blur, both from `maskPreview.ts`) and is then clamped to 0.002..0.12, as `privacy::one` clamps to `STRENGTH_RANGE`; the two limits are literals here, so a change to that range has to be made in both places. `roundness` is clamped to 0..0.5 and defaults to `DEFAULT_MASK_ROUNDNESS`; `feather` is floored at 0 and defaults to `DEFAULT_MASK_FEATHER`.

## privacyPx

```ts
export function privacyPx(m: PrivacyMask, vw: number, vh: number): PrivacyPx | null
```

Converts a mask to the pixels of a `vw` by `vh` frame. Returns `null` when the rect's shorter side is under one pixel, like `one` on the Rust side.

- `mn = [rect[0] * vw, rect[1] * vh]`, `mx = [rect[2] * vw, rect[3] * vh]`.
- `r = short * roundness` and `featherPx = vh * feather`, with `short` the in-frame rect's shorter side.
- **An edge on the frame's border is pushed past it.** With `past = r + featherPx + 1`, on each axis a `mn` at or below 1 becomes `-past` and a `mx` at or above `size - 1` becomes `size + past`. It is `privacy::one`'s push, done here because this is where the frame's size is known (`privacyAt` has none), and for the same reason: the corner rounding and the soft edge lie outside the outline, so a mask against the border would otherwise leave a small sharp triangle in the frame's corner.
- `full = vh * strength`, the strength at full ramp in this frame's pixels.
- `radius = round(full * k)`. `sigma = blurSigmaFor(radius)` for a blur with `radius >= 1`, else 0.
- `cell = 1 + max(0, full - 1) * k`, the pixelate's edge, growing from one pixel to `full` as the ramp rises.

*Why the radius is rounded before the sigma:* `veil::blur` rounds the radius to whole luma samples, and the preview does the same on its own pixel grid, so both ramps move in whole-pixel steps. A radius that rounds to 0 is no blur at all, matching the export's early return, and is why `sigma` is 0 there instead of `blurSigmaFor`'s floor of one pixel.

### Behaviors

- `sizes a default blur from the recording's height` - on a 1280x720 proxy, a default Blur over `[0.1, 0.2, 0.3, 0.4]` has corners `[128, 144]` and `[512, 432]`, corner radius 17.28, feather 7.2 and sigma `sqrt(210)` (radius 14, `720 * 0.02` rounded).
- `halves the blur radius half way up the ramp` - at 900 ms the radius is 7 and the sigma `sqrt(56)`.
- `pushes an edge on the frame border past it` - a Blur over `[0, 0, 0.2, 0.2]` on the 1280x720 proxy has `r` 8.64 (0.06 of the 144 px short side), a `mn` at or beyond `-(r + featherPx)` on both axes, and an unchanged `mx` of [256, 144].
- `grows pixel cells from one pixel to the full size` - a default Pixelate cell is 12.96 px at full strength and 6.98 px at half.

### Used by

- `src/editor/stage/mask/privacyLayer.ts` (`applyPrivacy`) - once per mask per frame, with the frame's own `videoWidth` and `videoHeight`.
