# src/editor/stage/objects/ObjectLayer.tsx

Lies over the stage while somebody shows what an effect is for.

## ObjectLayer

```ts
function ObjectLayer({ picking, frame, canvas: [w, h], timeMs, tOut, dirtyRef }: Props)
```

A click is a place on the object, or not on it when it was lit there. A drag is a box, which then has handles. A click on the webcam means the person. The object is lit and all else is dark.
