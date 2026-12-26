# src/editor/stage/camera/camZoomAction.ts

TS mirror of the webcam-on-zoom action (`acted_camera`, `apply_cam_zoom_action` and `cam_action_at` in `src-tauri/src/export/scene/cam.rs`, and `ZoomSettings::resolved_cam_action` in `src-tauri/src/settings/model.rs`). The export is the source of truth; this drives the live preview and must match it frame-for-frame.

**Why this file exists at all:** before it, the preview never shrank the webcam during a zoom - the auto-shrink lived only in the export path, so the editor silently disagreed with the rendered video on every zoom. These functions close that gap.

The action itself resolves in two layers: the per-zoom `Zoom.cam_action`, then the global `ZoomSettings` default. A `camera_moves` keyframe then moves the webcam from where the action left it (`frameCam.ts`).

## CamTuple

```ts
export type CamTuple = [number, number, number, number, number, number, number, number, number]
```

`PreviewLayout.cam`: `[x, y, w, h, radius, ringPx, ringR, ringG, ringB]`, all fractions of the preview canvas. *Why per-axis fractions:* `x`/`w` are over the canvas width and `y`/`h` over its height, so scaling about the centre works per-axis while using the identical multiplier the export computes in pixel space.

## CamShown

```ts
export interface CamShown { cam: CamTuple; alpha: number }
```

The webcam panel and how opaque it is, the pair every step here takes and returns. The export keeps both in one `Panel`.

## FULL_ACTION_ROOM

```ts
export const FULL_ACTION_ROOM = 0.25;
```

How much wider than the webcam the screen panel must be, as a fraction of the webcam's width, before the zoom acts on the webcam in full. Mirrors the Rust constant of the same name.

## zoomProgress

```ts
export function zoomProgress(scale: number, targetScale: number): number
```

TS mirror of the private `zoom_progress`: `0` at `scale` 1.0, `1` at `targetScale`, clamped outside. Shared by both the shrink and the fade so they cannot ride different curves.

## resolvedCamDefault

```ts
export function resolvedCamDefault(zoom: ZoomSettings): CamZoomAction
```

Mirror of `ZoomSettings::resolved_cam_action` - the GLOBAL default.

### Returns

`cam_zoom_default` when set; otherwise derived from the legacy pair: `{shrink:{to:camera_shrink_min}}` when `camera_shrink` is on, else `"stay"`. *Why the fallback:* configs written before `cam_zoom_default` existed must resolve to exactly today's behavior (shrink to 0.62).

## resolveCamAction

```ts
export function resolveCamAction(
  zooms: Zoom[], tMs: number, fallback: CamZoomAction, fallbackScale: number,
): [CamZoomAction, number]
```

Mirror of `cam_action_at`. The highest-`layer` zoom containing `tMs` supplies BOTH the action and its OWN `scale`; ties go to the LAST such zoom, matching Rust's `max_by_key`.

**Returns the winning zoom's own scale, not just its action.** `Zoom.scale` is a first-class per-zoom slider (presets 1.6/2.2/2.8), and `zoomProgress` (used by both `applyCamZoomAction` and `camZoomAlpha`) divides by whatever scale it is handed - so a 1.6x zoom fed the global `fallbackScale` (e.g. 2.2) could only ever reach ~50% shrink/hide progress, never its own full effect. Unlike `cam_action` (which a zoom may leave unset, inheriting `fallback`), `Zoom.scale` is never optional - so ANY active zoom reports its own scale, even one whose ACTION inherits the global default. Only when NO zoom is active at `tMs` does the return fall back to `[fallback, fallbackScale]`.

### Behaviors worth knowing

- Overlap resolution deliberately matches `CameraSim`'s highest-layer-wins rule - if they disagreed, the webcam would follow one zoom while the framing followed another.
- `resolveCamAction([zoom()], t, fallback, TS)` (an active zoom with no `cam_action`) returns `[fallback, zoom.scale]`, NOT `[fallback, TS]` - the action inherits, the scale never does.

## applyCamZoomAction

```ts
export function applyCamZoomAction(cam: CamTuple, action: CamZoomAction, scale: number, targetScale: number): CamTuple
```

The GEOMETRY half of the mirror. `shrink` scales the panel about its own centre - rect, radius and ring width all by the same smoothstepped factor `m = 1 + (clamp(to, 0.1, 1) - 1) * smoothstep(z)`, exactly like `shrink_camera`. `hide` and `stay` leave geometry untouched.

### Behaviors worth knowing

- `is the identity at no zoom` (vitest): at `m = 1` the result still round-trips through `cx - w/2`, landing ~1e-16 off. The Rust performs the identical recompute, so that is parity, not drift - the test asserts closeness, not bit-equality.
- Ring colour (elements 6-8) is never touched, matching the Rust's `..panel`.

## camZoomAlpha

```ts
export function camZoomAlpha(action: CamZoomAction, scale: number, targetScale: number): number
```

The ALPHA half: the factor to multiply the webcam's draw alpha by. `hide` fades to 0 as the zoom deepens (`1 - smoothstep(z)`, matching the Rust); every other action returns 1.

*Why split from `applyCamZoomAction`:* `PreviewLayout.cam` carries no alpha channel, so the fade cannot be expressed in the tuple. Keeping it a separate pure function let `hide` be fully unit-tested well before its actual caller landed.

`actedCam` multiplies the layout's own `camAlpha` by it, so a webcam that a layout change is fading keeps fading.

## actedCam

```ts
export function actedCam(
  base: CamShown, screenW: number, zooms: Zoom[], zoom: ZoomSettings, tMs: number, scale: number,
): CamShown
```

The webcam with the zoom's action on it, for one frame. Mirrors `acted_camera`.

### Inputs

- `base` - the layout's own webcam panel and opacity for this frame.
- `screenW` - the screen panel's width, in the same fraction of the canvas as `base.cam[2]`.
- `zooms` / `zoom` / `tMs` / `scale` - as in `frameCamLayout`.

### Implementation

1. `resolveCamAction` picks the zoom that governs `tMs`; its action is applied to `base`.
2. **One zoom taking over from another** (`takenOver`, private, mirrors `taken_over`). When another zoom governed the moment just before this one took over, the result is blended from what THAT zoom's action gives at the same scale, by a smoothstep over the time the camera itself needs to arrive (what is left of this zoom's own zoom-in, or a whole zoom-in when it comes back from under another). Without it the webcam changed size in one frame where two zooms with different scales or actions meet.
3. **A webcam about as wide as the screen** gets only a share of the action, `clamp((screenW / camW - 1) / FULL_ACTION_ROOM, 0, 1)`. A webcam wider than the screen panel is not a corner bubble and is left alone. The share is gradual, so a layout change that grows the webcam past the screen lets go of the zoom instead of dropping it.

### Behaviors

- `never pops the webcam when it is deeper`, `fades the webcam in and out when one hides it and the other does not` and `a webcam growing past the screen lets go of the zoom gradually` (`frameCamJump.test.ts`).
