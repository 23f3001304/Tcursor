# src/editor/inspectors/zoom/ZoomTuning.tsx

## ZoomTuning

```tsx
export function ZoomTuning({ zoom, zooms, room, upd, onCamera }): JSX.Element
```

The Fine-tune of a zoom: the curve, the two times, Stay while I type, what the camera does, Start and End.

- **Stay while I type** (`smart_typing`): the zoom ends just after the typing that starts in it.
- **The camera** picker is there only when the recording has one. `onCamera` is left out otherwise.
