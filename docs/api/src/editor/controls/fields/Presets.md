# src/editor/controls/fields/Presets.tsx

A row of ready-made mixes of several settings.

## Presets

```ts
export function Presets<T extends string>({ value, options, onPick, ariaLabel }: {
  value: T | null; options: { value: T; label: string; title?: string }[];
  onPick: (v: T) => void; ariaLabel: string;
}): JSX.Element
```

A `Segmented` for settings that can also be tuned one by one. `value` is `null` when the user's own values match no preset. Then a last choice named Custom appears and is the active one. *Why:* with nothing active the row looked broken. Clicking Custom changes nothing.

### Used by

- `src/editor/panels/cursor/CursorPanel.tsx` - Movement.
- `src/hud/settings/tabs/ZoomTab.tsx` - how zooms feel.
