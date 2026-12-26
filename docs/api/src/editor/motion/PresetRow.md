# src/editor/motion/PresetRow.tsx

The picker for a named curve. The list is a prop, so the pages, the timeline's curve popover and the settings can each offer their own.

## CUSTOM

`"custom"`. The value shown when a curve matches no preset, and what `presetOf` returns.

## PresetRow

```tsx
export function PresetRow(props: {
  presets: { id: string; name: string; feel?: string }[];
  value: string;
  onPick: (id: string) => void;
}): JSX.Element
```

A `Picker` that reads `Curve: Smooth`. It was a row of five segments, which did not fit a page of 212px. A preset's `feel` is the tooltip of its row.

Custom is in the list only while it is the answer. There is nothing to switch to: the way to a custom curve is to drag the graph.
