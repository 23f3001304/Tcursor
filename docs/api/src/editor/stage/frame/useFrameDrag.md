# src/editor/stage/frame/useFrameDrag.ts

Dragging a frame on the picture.

## Grip

```ts
export type Grip = "move" | "size" | "turn"
```

## useFrameDrag

```ts
export function useFrameDrag(held: Held, canvas: Pt, onApply: (op: EditOp) => Promise<EditDoc | null>)
```

The frame follows at once. What it holds is changed when the pointer rests and when it is let go, like with a slider, so the engine is not asked for every step.

### Used by

`PickedFrame`
