# src/editor/inspectors/free/motion/card/Sets.tsx

A row of buttons, one for each of several sets, in the folds of the movement.

## Sets

```tsx
export function Sets({
  label, names, at, most, more, onPick, onDrop, onAdd,
}: { label: string; names: readonly string[]; at: number; most: number; more: string; onPick: (at: number) => void; onDrop: (at: number) => unknown; onAdd: () => unknown }): JSX.Element | null
```

Nothing while there are none. The plus is gone when there are `most` of them.

### Used by

`PlayFold`, `MarksFold`
