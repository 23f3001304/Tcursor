# src/editor/menu/MenuList.tsx

The rows of a menu or submenu, with separators.

## MenuList

```tsx
export function MenuList(props: {
  rows: readonly MenuItem[]; lit: (k: number) => boolean;
  onOver: (k: number) => void; onPick: (k: number) => void;
}): JSX.Element
```

Rows rise in one after another. An empty list says "Nothing by that name". Rows are keyed by label, so labels in one list must be unique.

### Used by

- `src/editor/menu/MenuBox.tsx`.
