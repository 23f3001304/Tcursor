# src/editor/stage/camera/camera.ts

Reads the camera track the backend computed, at any time.

## Cam

```ts
export interface Cam { scale: number; cx: number; cy: number; curx: number; cury: number }
```

The zoom scale, the camera centre and the cursor position, as fractions.

## camAt

```ts
export function camAt(track: CamSample[], ms: number): Cam
```

A binary search and a straight blend between the two samples around `ms`. Outside the track the end samples hold. An empty track gives no zoom, centred.
