# src/editor/stage/pick/usePicturePress.ts

The click and right click handlers of the preview canvas.

## usePicturePress

```ts
export function usePicturePress(p: StageProps, s: { canvasW, canvasH, tOut, arranging, aimUnder }): { onClick, onContextMenu }
```

Converts the pointer to canvas pixels and calls `thingAt`. In aim mode a click sets the zoom target instead of picking. Nothing happens while arranging, and the right click menu is also off in camera Move mode.
