# src/editor/inspectors/look/fields/Place.tsx

Where an effect goes in the picture.

## nextPart

```ts
export function nextPart(parts: readonly Rect4[]): Rect4
```

A box as big as the last one, a little further, so it never hides under it.

## Place

```tsx
export function Place({ look, entry, mid, upd }): JSX.Element | null
```

- An effect with one place (`needs: ["rect"]`) follows the pointer, or stays in "My box", which starts in the middle of what is in view and is dragged on the picture (`stage/mask/lookBoxes.ts`).
- One with parts (`needs: ["parts"]`) finds them itself until there is a box. Up to seven, each with its number and a button to remove it.
- `null` for all others.
