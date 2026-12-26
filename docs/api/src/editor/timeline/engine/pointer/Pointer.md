# src/editor/timeline/engine/pointer/Pointer.ts

All mouse, pen and wheel input on the timeline canvas.

## Pointer

```ts
export class Pointer {
  constructor(line: Engine)
  get heldIds(): ReadonlySet<string>
  at(e: { clientX: number; clientY: number }): { x: number; y: number }
  cancel(): boolean
  nudge(dt: number): boolean
  destroy(): void
}
```

A press becomes one `Hold`:

- On the ruler: seek.
- On a block: move it or an edge, or reorder a clip. Shift or Ctrl adds or removes it from the pick. A move carries the other picked blocks of the same kind.
- On nothing with Shift or Ctrl: a selection box. Otherwise, or with the middle button: pan, with a throw on release.

A click on empty zoom track adds a zoom. Elsewhere it clears the pick. A click on a block that was not dragged picks it alone and calls `show`, which seeks into it unless the video is playing. A clip that was pressed and not dragged is shown the same way. A right click picks the block under it first. `cancel` abandons the drag and returns whether there was one. The wheel listens on the whole `.e-tracks` area.
