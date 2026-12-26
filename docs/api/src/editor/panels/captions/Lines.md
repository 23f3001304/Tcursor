# src/editor/panels/captions/Lines.tsx

The list of all caption lines, editable in place.

## lineOp

```ts
export function lineOp(cap: Caption, text: string): EditOp | null
```

The edit for a line that lost focus. `null` when only outer spaces differ. An emptied line removes the caption.

## Lines

```tsx
export function Lines({ captions, sel, onPick, onApply }): JSX.Element
```

The picked line, or else the line under the playhead, is marked and scrolled into view. It does not scroll while the user is inside the list. Focusing a line or pressing its time picks it. Enter saves, Escape puts the old words back. Right click offers play from here, split, join and delete.
