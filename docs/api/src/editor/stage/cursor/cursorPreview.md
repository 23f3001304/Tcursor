# src/editor/stage/cursor/cursorPreview.ts

Draws the export cursor in the editor preview. Two cursors live here: the REAL recorded OS cursor, composited from the project's captured layer for the `"system"` style (the mirror of Rust `export::cursor::captured`), and the synthetic Enhanced sprite - resolved by shape at a time, then blitted with click-bounce and the motion trail of `cursorTrail.ts`. Kept separate from `previewCanvas.ts` since it's reused as-is regardless of how the position was projected (raw crop, or the whole-frame zoom crop).

## DrawCursor

```ts
export interface DrawCursor {
  style: string; size: number; clickBounce: boolean; bounceIntensity: number; motionBlur: number;
  kinds: CursorKindSample[];
  sprites: Map<string, HTMLImageElement>;
  hots: Map<string, [number, number]>;
  canvasH: Map<string, number>;
  captured: CapturedLayer | null;
  busy: BusySpec | null;
  busyFrames: HTMLImageElement[];
  tiltDeg: number;
  trail: Trail;
}
```

Everything needed to draw the export cursor: the recording's cursor `style`/`size` + click-bounce + motion-blur settings, the cursor-shape track (`kinds`), the decoded sprite images by lowercase type name (`sprites`) with their hotspots (`hots`, 0..1 of the sprite) and original canvas heights (`canvasH`) for uniform scaling, `captured` (the real recorded cursor layer, or `null`), `busy`/`busyFrames` (pack format v2's animated busy state - the selected pack's declared animation and its explicit frames, empty unless it ships them), and `trail` - where the pointer has been in the last tenth of a second (`cursorTrail.md`).

**Which cursor draws.** A non-null `captured` wins and the synthetic path is skipped entirely; `Stage` populates it only when the doc style is `"system"` and the recording has a layer, so this field IS the gate (mirroring Rust `captured::draws_captured`). Otherwise the synthetic sprite is drawn only for `style === "enhanced"` (Hidden = none; System = the OS cursor is already baked into a pre-layer capture). That second gate stays a plain style check on purpose: for a PRE-LAYER `System` recording with no baked cursor and no layer, `Stage` substitutes an effective `"enhanced"` style (plus an empty `kinds` array, no bounce and no trail) so the plain-OS fallback reuses this exact draw path - see `Stage.md`.

### Used by

- `src/editor/stage/canvas/previewCanvas.ts` - `drawPreview` passes the zoom-projected cursor position through to `drawCursorSprite`.
- `src/editor/hooks/stage/useCursorSprites.ts` - builds `CapturedLayer` from the `cursor_layer` DTO.

### DrawCursor::material

```ts
material: string | null;
back: string;
```

The two halves of the **glass cursor material**, threaded in by `useCompositeLoop` from the pack DTO and the doc's cursor settings respectively.

- `material` - `"glass"` when the pack's sprites are LENSES (Rust `fx_lens`). The sprite is then drawn at `cursorGlass.ts::GLASS_ALPHA`, and its states CROSS-FADE through one interpolated box instead of snapping.
- `back` - `CursorSettings.back`. `"glass"` draws the disc/pill behind the cursor.

Both live on `DrawCursor` rather than being read from a hook inside the draw, for the same reason every other field does: the draw is a pure function of what it is handed, so `previewCanvas.ts` can call it for a live frame and a test can call it for a fixed one.

The geometry and the numbers are in `cursorGlass.ts`, which also documents everything the canvas deliberately does NOT do (no refraction, no frost, no shadow, no click squash, no selection stretch).

### DrawCursor::back

See `DrawCursor::material`.

### DrawCursor::tiltDeg

```ts
tiltDeg: number;
```

This frame's **motion lean** in degrees (`cursorTilt.ts`), the mirror of what Rust hands `cursorset::draw` as `tilt_deg`. Composed with whatever rotation the busy pose already carries, so a spinning busy cursor thrown across the screen does both at once about the same hotspot - one transform, not two.

*Why it arrives as a number rather than being computed here:* the lean is a filter over time, advanced exactly once per tick, and the draw must stay a pure function of what it is handed. `useCompositeLoop` owns the filter state (next to the motion trail's, and reset on the same leaps) and calls `cursorTilt.ts`'s `tiltFromCam` once per frame.

## cursorAt

```ts
export function cursorAt(kinds: CursorKindSample[], ms: number): string
```

The cursor type active at output time `ms` (binary search: the last sample with `t <= ms`), default `"arrow"`.

## CapturedLayer

```ts
export interface CapturedLayer {
  track: [number, number][];
  images: Map<number, HTMLImageElement>;
  hots: Map<number, [number, number]>;
  srcW: number;
}
```

The recording's captured OS-cursor layer, decoded: the `[t, id]` timeline in output ms, each real cursor bitmap by layer id, each one's hotspot in CAPTURED pixels (not a 0..1 fraction, unlike `DrawCursor.hots` - the bitmap is drawn at its own size scaled by `capturedScale`, so pixels are the natural unit), and `srcW`, the recorded video's own width. Built by `useCursorSprites` from the `cursor_layer` command's DTO; mirrors Rust `export::cursor::captured::CapturedCursors`.

*Why `srcW` is on the layer and not read off the `<video>`:* the preview plays a downscaled proxy, so `videoWidth` is not the source width. The bitmaps are in source pixels, so without the real one they cannot be sized against the screen content (`cursorPanel.ts`'s `contentScale`).

## idAt

```ts
export function idAt(track: [number, number][], ms: number): number | null
```

The captured cursor id showing at output time `ms` (binary search: the last sample with `t <= ms`), or `null` before the first sample and on an empty track. The TS mirror of Rust `CursorLayer::id_at`.

*Why `null` rather than a default the way `cursorAt` returns `"arrow"`:* there is no universal fallback BITMAP the way Arrow is a universal fallback shape, so "nothing captured yet" has to mean "draw nothing". Note that `0` is a real id - callers must test `=== null`, not falsiness.

## CursorPlace

```ts
export interface CursorPlace {
  pos: [number, number];
  panel: number;
  clip: [number, number, number, number];
  alpha: number;
  capturedScale: number;
}
```

Where and how the pointer goes on the canvas this frame, the mirror of Rust `cursorset::Place`. `drawCursorLayer` builds it.

- `pos` - the canvas point the hotspot sits on, already projected through the zoom crop.
- `panel` - the screen panel's scale-down factor (`cursorPanel.ts`'s `panelFactor`, 0.1..1.0): a smaller screen gets a smaller pointer.
- `clip` - canvas px `[x0, y0, x1, y1]` that hold the pointer and its trail (`panelClipRect`), so neither spills onto the background or the webcam. It can be inverted (`x0` past `x1`) when the panel is outside the zoom crop.
- `alpha` - the screen panel's opacity. The pointer, its trail and the recorded pointer fade with the screen.
- `capturedScale` - canvas px per SOURCE px (`contentScale`), for the recorded pointer only. *Why it is not `panel`:* recorded bitmaps are in source pixels, while the pack's sprites are made for the output canvas. Sizing the former by `panel` drew a 4K take's pointer at about twice its size.

## drawCaptured

```ts
function drawCaptured(ctx: CanvasRenderingContext2D, place: CursorPlace, now: number, cap: CapturedLayer): void
```

Draws the REAL recorded pointer: hotspot on `place.pos`, at `place.capturedScale` and `place.alpha`, clipped to `place.clip`. The mirror of Rust `CapturedCursors::draw`. No bounce, no trail, no glide: `"system"` is the pointer that was on screen, not an idealised one. Does nothing while the image is still decoding, or before the first track sample.

`clipTo` sets the clip for this and for the pack's pointer.

## bounceScale

```ts
export function bounceScale(clicks: ClickSample[], now: number, on: boolean, intensity: number): number
```

The dip after a click: the pointer shrinks by up to 36% (times `intensity`, held to 0..1) and is back to full size 180 ms later. Only the last click at or before `now` counts. A port of Rust `bounce_scale`.

- `dips on a click and never by more than the export does (Rust bounce_scale)`

## Box

```ts
type Box = [number, number, number, number];
```

Left, top, width and height in canvas px.

## scaled

```ts
const scaled = ([x, y, w, h]: Box, [px, py]: [number, number], k: number): Box
```

The box `k` times as large about a point.

## GROW_FROM

```ts
const GROW_FROM = 0.7;
```

How small a shape is when it appears or has gone. Must stay equal to Rust `face::GROW_FROM`.

## grown

```ts
const grown = (share: number) => number
```

The size of a shape that has `share` of the opacity.

## shapeOf

```ts
function shapeOf(c: DrawCursor, kind: string, frame?: HTMLImageElement): Shape | null
```

The picture, hotspot and canvas height of a shape, or the arrow's when the pack has none for it. `frame` puts a picture of a busy animation in its place. `null` while the picture is still loading.

## drawCursorSprite

```ts
export function drawCursorSprite(
  ctx: CanvasRenderingContext2D, place: CursorPlace, [now, tOut]: [number, number],
  c: DrawCursor, clicks: ClickSample[], outH: number,
): void
```

Draws the pointer at `place`. Mirrors the export's `cursorset::draw` with `cursordraw::draw_cursor` (solid) and `cursormorph::draw_glass` (glass).

### Inputs

- `[now, tOut]` - clip time and output time. The shape and the click dip read `now`, as the export reads `ev_t`; the trail and the busy animation read `tOut`, its `out_t`.
- `c: DrawCursor` - the settings and pictures. A non-null `c.captured` draws the recorded pointer and nothing else; otherwise only `c.style === "enhanced"` draws.
- `clicks: ClickSample[]` - the click track, for the dip.
- `outH: number` - the canvas height; the pointer is `c.size * outH * 0.033 * place.panel` high (`c.size` held to 0.4..3), independent of the zoom.

### Implementation

1. Nothing when `place.clip` is empty. This comes before the trail is touched.
2. The recorded pointer draws and returns. It has no trail, so the trail stays as it is.
3. `reach` adds this frame's place to the trail on `tOut`.
4. Resolve the shape, the previous shape and how far the change has come (`cursorMorphAt`). A solid pointer draws both in place, the old one shrinking and fading as the new one grows in (Rust `face::shares`). A glass one draws both in one interpolated box, the old one at `1 - m` and the new one at `m`.
5. Clip, then draw the glass back, the trail and the pointer. The back is drawn only at half opacity or more, where the export's lens is drawn too (`fx/lens/build.rs`), and it sits on the interpolated box for a solid pointer as well.
6. The trail's copies are the current picture, upright, never leaning or spinning: copies that each turn on their own read as noise. A glass pointer's copies use the interpolated box moved to each spot.

### The busy state animates, and the pointer leans

A solid busy pointer takes `busyPose(c.busy, tOut)` whole: its rotation, its pulse, or its picture when the pack ships `busy_NN.png` files. Those pictures belong to the busy shape alone. A glass pointer takes the picture too, or the rotation times how much of the busy shape is showing, so the spin comes and goes with the change of shape (Rust `morph_at`). `c.tiltDeg` is added to that angle, and the whole pointer turns once about its hotspot, so it never leaves the point it is pointing at.

The geometry is the export's; the resampling is Canvas2D's own.

### Behaviors

`cursorDraw.test.ts`, on a canvas that records each picture with its opacity and angle:

- `fades with the screen, trail and recorded pointer included`
- `draws the trail on the output clock, oldest first, upright, under the leaning pointer`
- `drops the glass back below half, like the export's lens, and keeps the pointer`
- `shows the pictures of a busy pack on the busy pointer only`
- `hands one shape over to the next, and starts on the first one`
- `plays the pictures of a waiting glass pointer without turning them`
- `turns a glass pointer's spin in and out with the change of shape`
