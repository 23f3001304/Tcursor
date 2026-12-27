# src/editor/inspectors/made/formulas/PartCard.tsx

One part with its formulas.

## PartCard

```tsx
export function PartCard({ at, place, draft, open, onOpen }): JSX.Element
```

Only formulas that are in use are shown, the others are in a list to add. An emptied one is not in use any more, but its field stays while it is being written anew.
