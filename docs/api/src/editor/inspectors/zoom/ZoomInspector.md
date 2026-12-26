# src/editor/inspectors/zoom/ZoomInspector.tsx

The page of a zoom.

## ZoomInspector

```tsx
export function ZoomInspector({ zoom, zooms, ids, room, onApply, aimMode, moveMode, onAimMode, timeMsRef, onSeek, hasWebcam }): JSX.Element
```

- **Amount**, 1.1 to 4 times, the range of the timeline's quick bar.
- **Movement**: Calm, Smooth, Snappy (`movement.md`). A card's picture is the real curve, and its width is the real time next to the other two.
- **Look at**: Follow cursor or One spot. For one spot there is a button that turns on aiming, and the next click on the picture sets the spot. It is off while the zoom is moved by hand, because both would want the same click. Following the cursor turns aiming off.
- **Make all N like this** copies the amount, the movement and the camera to every other zoom in one step (`matchOps`). It is shown for a single picked zoom, and reads "All N zooms match" when there is nothing to copy.
- The rest is in `ZoomTuning.md`.

Changing where a zoom looks, or what the camera does, is invisible when the playhead is outside the zoom, so both also move the playhead into it (`zoomScopedSeekMs`).
