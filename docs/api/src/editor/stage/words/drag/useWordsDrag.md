# src/editor/stage/words/drag/useWordsDrag.ts

Dragging the frame of a free text.

## Grip

```ts
export type Grip = "move" | "size" | "turn";
```

## useWordsDrag

```ts
export function useWordsDrag(box: WordBox, canvas: Pt, onApply: (op: EditOp) => Promise<EditDoc | null>)
```

The frame follows at once. The words are changed when the pointer rests and when it is let go, like with a slider, so the engine is not asked for every step.

### Used by

`WordsFrame`
