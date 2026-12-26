# src/editor/inspectors/camera/cameraMoveModel.ts

## camGraphInput

```ts
export function camGraphInput(move: CameraMove, moves: readonly CameraMove[]): GraphInput
```

A camera move for the curve graph. It runs from the move before to its own time. The first move starts `KF_BLEND_MS` before its time, the window the preview and the export blend over.

## CAM_SHAPES

The four shapes, named in one short word so that four cards fit in 212px.
