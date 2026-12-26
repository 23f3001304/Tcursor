# src/editor/menu/MenuLine.tsx

One row of a menu.

## MenuLine

```tsx
export function MenuLine(props: {
  row: MenuRow; index: number; lit: boolean; onOver: () => void; onPick: () => void;
}): JSX.Element
```

A row with `on` set is a checkbox item. A row with `picture` shows only the picture and keeps its label for screen readers. `onPointerMove` also lights the row, so a pointer that was already resting there lights it once it moves.

### Used by

- `src/editor/menu/MenuList.tsx`.
