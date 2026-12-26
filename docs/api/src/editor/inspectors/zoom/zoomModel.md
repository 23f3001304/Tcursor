# src/editor/inspectors/zoom/zoomModel.ts

The decisions of the zoom page.

## zoomGraphInput

```ts
export function zoomGraphInput(zoom: Zoom, zooms: readonly Zoom[]): GraphInput
```

The zoom for the curve graph, with the nearest zoom on each side.

## TargetMode

`"cursor" | "spot"`.

## targetMode

Which of the two a zoom's target is.

## targetForMode

```ts
export function targetForMode(mode: TargetMode, current: ZoomTarget): ZoomTarget
```

The target to write. Picking One spot again keeps the spot that was aimed at. The first time it is the middle of the picture.

## CAMERA_ACTIONS

The four things the camera can do during a zoom: as usual (nothing stored, the project's setting applies), stay, shrink to 62%, hide.

## cameraActionId

The id of the stored one. Any shrink counts as shrink, whatever its size.

## zoomScopedSeekMs

```ts
export function zoomScopedSeekMs(nowMs: number, startMs: number, endMs: number): number | null
```

Where to put the playhead so a change to the zoom can be seen: its middle, or `null` when the playhead is already inside.

## matchOps

```ts
export function matchOps(zoom: Zoom, zooms: readonly Zoom[]): EditOp[]
```

The ops that make every other zoom like this one: amount, curves, times and camera, only where they differ. It never touches when a zoom happens or its row. A zoom's own spot stays, unless this one follows the cursor, because one spot is rarely right for another moment.
