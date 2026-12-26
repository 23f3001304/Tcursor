# src/editor/panels/camera/useSpot.ts

Reads and writes the camera spot (keyframe) at the playhead.

## useSpot

```ts
export function useSpot(doc: EditDoc, draft: RefObject<CamPose | null>, stillSize: number, applyOp): { read, change, keep }
```

- `read(ms)` tells whether a spot sits at that time, and the size, shape and roundness in force.
- `change(patch)` writes the patch to the spot at the playhead. If a drag draft exists it is updated too, and its position is saved with the patch.
- `keep()` saves what is on screen now as a spot: the draft, else the path between spots, else the middle at `stillSize`.

A time before the first spot or after the last one is read as that end spot, so a new spot starts where the camera is.
