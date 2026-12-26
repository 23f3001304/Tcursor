# src/hud/parts/ChoiceMenu.tsx

The list a source row opens: the devices to choose from, as wide as the row.

## Choice

```ts
export interface Choice { id: string; label: string }
```

One entry.

## ChoiceMenu

```ts
export function ChoiceMenu({ anchor, label, options, value, onPick, onClose }: {
  anchor: HTMLElement; label: string; options: Choice[]; value: string | null;
  onPick: (id: string) => void; onClose: () => void;
}): JSX.Element
```

- It mounts in the window's root (`portalHost`), not in the row, so nothing cuts it off.
- It opens under the row, or above it when it would reach Record: the window ends just below, and a menu lying over
  the red button would make a slip start a recording. Past 220px it scrolls.
- The entry in use has the focus when it opens. Arrow keys, Home and End move, Enter picks, Escape and Tab close it
  and give the focus back to the row. A press outside closes it.

### Used by

- `src/hud/parts/SourceRow.tsx`.
