# src/editor/stage/words/WordsFrame.tsx

The frame around a picked free text.

## PickedWords

```tsx
export function PickedWords({
  boxes,
  canvas,
  p,
}: {
  boxes: readonly WordBox[];
  canvas: Pt;
  p: Pick<StageProps, "sel" | "onApply" | "onWords">;
}): JSX.Element
```

Drag it to move, a corner for the size, the handle above for the turn. A double click goes to the words. It is not there while the video plays or something else is placed.

### Used by

`Stage`
