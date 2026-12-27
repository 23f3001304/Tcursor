# src/editor/inspectors/look/fields/LiveColour.tsx

A colour that is only sent when the person stops at one.

## coloursFor

```ts
export function coloursFor(first: Rgb): NamedColor[]
```

The colour the effect came with and two usual ones. The last field of the row takes any other colour.

## LiveColour

```tsx
export function LiveColour({ label, value, first, options, onChange }): JSX.Element
```

The colour window of Windows sends every step of a drag. The row shows each of them, but only the last is sent, 350 ms after the drag stops, so a drag is one step to undo. A press on one of the ready colours is sent at once. `options` are other colours than the usual ones, and without a `first` the value itself stands first.
