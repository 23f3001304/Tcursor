# src/editor/stage/camera/frameCam.ts

The single place the preview decides what drives the webcam PiP on a given frame, mirroring `posed_camera` (`src-tauri/src/export/scene/cam.rs`), which `FrameRenderer::step_camera` calls once per exported frame.

**Why it is its own module:** the ORDER is the parity-critical part. The zoom's action on the webcam comes first, the camera keyframes second and FROM what the action left, so a keyframe picks the webcam up where the zoom has it and puts it down there again.

## frameCamLayout

```ts
export function frameCamLayout(
  base: PreviewLayout | null, t: number, scale: number,
  moves: CameraMove[], drag: CamPose | null, zooms: Zoom[], zoom: ZoomSettings,
  ow: number, oh: number,
): PreviewLayout | null
```

Returns `base` with its `cam` panel replaced by whatever governs this frame.

### Inputs

- `base: PreviewLayout | null` - the layout resolved for this frame (already cross-faded across any layout-segment boundary). Returned untouched when it has no camera panel.
- `t: number` - playhead time in milliseconds.
- `scale: number` - the current zoom scale from `camAt`. *Why passed in:* the caller already computed it for the base draw; recomputing risks the two disagreeing.
- `moves: CameraMove[]` - `doc.camera_moves`.
- `drag: CamPose | null` - the live Move-mode pointer pose, or null. *Why it outranks the sampled track:* the PiP must follow the cursor without writing to the backend every frame; the drag only commits a keyframe on release.
- `zooms: Zoom[]` / `zoom: ZoomSettings` - resolve the smart action (per-zoom override, then global default).
- `ow` / `oh` - the preview canvas's pixel dims (its backing store, sized from `PreviewLayout.canvas`), the basis `PreviewLayout` fractions use.

### Returns

1. `actedCam` (`camZoomAction.ts`) - the layout's webcam panel with the zoom's action on it: shrunk, faded or untouched.
2. **No keyframe and no drag** - that panel, its alpha in `camAlpha`.
3. **A keyframe or drag** - `overrideCamPanel` replaces the rect and sets the radius from the pose's own shape (a keyframed circle/rounded/rect, morphing between keyframes) or, for a shapeless pose like the drag draft, scales it with the ring width by the height ratio, so a circle stays round. The live pose `camMoveAt` eases out of and back into is `liveCamPose` of the ACTED panel. The alpha goes from the acted one to the layout's own by `camMoveHold`: a webcam that a zoom hides is shown again while a keyframe holds it. A live drag counts as fully held.

### Behaviors

- `a moved webcam is picked up and put down where a zoom ... has it` - with a keyframe in the middle of a zoom that shrinks or hides the webcam, neither the width nor the opacity jumps on the way in or out, and at the keyframe the webcam is fully shown at the size it was given. The old order (a keyframe skipped the action altogether) made it jump 134 px or pop from hidden to shown in one frame, 350 ms before the first keyframe and after the last.
- `leaves geometry alone - hide is a pure alpha effect`
- `skips the alpha adjustment while a camera_moves keyframe/drag owns the frame`
- `is a no-op when there is no camera panel`

`frameCamJump.test.ts` ports `scene/cam_jump_tests.rs`: ten seconds at 60 frames per second, no step over 16 px of width or 12% of opacity.

### Notes

- `scale` comes from the backend's `camera_track`, which already carries `shown_zoom` (the zoom easing off as the screen panel fades away). Nothing on this side applies it again.
