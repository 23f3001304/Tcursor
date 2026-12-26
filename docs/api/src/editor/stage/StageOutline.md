# src/editor/stage/StageOutline.tsx

The one thing the AI review sheet draws outside the AI panel: a white box around the region a proposal named, while that proposal is being previewed.

## StageOutline

```tsx
export function StageOutline({ rect, canvasW, canvasH, layout, track, tOut }: {
  rect: [number, number, number, number] | null;
  canvasW: number; canvasH: number; layout: PreviewLayout | null;
  track: CamSample[]; tOut: number;
}): JSX.Element
```

### Behavior

**A marker, never a mode.** `pointer-events: none` and `aria-hidden`: the canvas underneath keeps its click-to-zoom exactly as it was, and nothing about the stage changes state while an outline is up.

**It tracks the picture.** `outlineRect` (`director/review/outline.md`) re-projects the region through the camera crop sampled at `tOut` on every render, so the box follows a zoom as it ramps instead of floating over it, and disappears on its own once the crop pushes the region off frame.

**Always mounted, conditionally filled.** `Stage` renders it unconditionally and passes `rect: null` for "nothing" - that is what keeps the `AnimatePresence` exit alive, so the outline fades out instead of blinking away. Reduced motion drops both the fade and the enter.

**The dim is a shadow.** One `box-shadow` with a 9999px spread darkens everything but the region, cut off by the `.e-over.cut` wrapper, which has the picture's rounded corners. The edge is the same white line on a dark hairline that every mark over the video has.

### Used by

- `src/editor/stage/Stage.tsx` - from the `outline` prop, which `ShellStage` fills from `ShellProps.stageOutline`.
