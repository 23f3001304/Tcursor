# src/editor/panels/effects/shelves/Shelf.tsx

One shelf of the Effects page.

## Shelf

```tsx
export const Shelf: ({ of, count, children }: { of: ShelfKey; count?: number; children: ReactNode }) => JSX.Element
```

A heading with how many effects there are, and what is on it. `data-shelf` is how `useShelves` finds it.
