# src/editor/shell/dialogs/ShortcutsOverlay.tsx

The keyboard shortcuts sheet, opened with `?` or from the More menu.

## ShortcutsOverlay

```tsx
export function ShortcutsOverlay({ open, onClose }: { open: boolean; onClose: () => void }): JSX.Element
```

Draws `SHORTCUTS` (`shortcuts.md`) and holds no list of its own: every group is a heading over a well of rows, each a plain description and its key caps. The groups flow into two columns that balance themselves, so a longer list needs no layout work. `?` and Escape both close it.

### Used by

- `src/editor/shell/dialogs/EditorDialogs.tsx`
