# src/editor/timeline/menus/kindItems.tsx

Menu rows that depend on what is picked.

## SPEEDS

```tsx
export const SPEEDS: Choice<number>[]
```

The speed presets, also used by `placeMenu`.

## kindItems

```tsx
export function kindItems(p: ShellProps, picked: Picked): MenuItem[]
```

Zoom, text, the effects of the catalogue, the free text and sounds have their own files. Effects get strength (blur and pixelate) or darkness, and one blur or pixelate can be swapped for the other. Layouts get the arrangement, speed changes the rate, captions edit, join and look. A choice applies to every picked thing of that kind.
