# src/editor/stage/frame/PickedFrame.tsx

The frame around a picked free text or graphic.

## PickedFrame

```tsx
export function PickedFrame({ all, canvas, p }: { all: readonly Held[]; canvas: Pt; p: Pick<StageProps, "sel" | "onApply" | "onWords"> }): JSX.Element | null
```

Drag it to move, a corner for the size, the handle above for the turn. A double click goes to the words. It is not there while the video plays or something else is placed.

### Used by

`Stage`

### Behaviours

- `stands around its parts and moves all of it`
- `grows around its own middle, not around the middle of the picture`
- `stands around the words`
- `follows the pointer at once and changes the words when it is let go`
- `changes the size at a corner and says it`
- `turns at the handle above`
- `goes to the words with a double click`
