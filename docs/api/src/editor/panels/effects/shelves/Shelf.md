# src/editor/panels/effects/shelves/Shelf.tsx

One shelf of a long page: Effects or Graphics.

## Shelf

```tsx
export const Shelf: ({ of, name, count, children }: { of: string; name: string; count?: number; children: ReactNode }) => JSX.Element
```

A heading with how much is on it, and what is on it. `data-shelf` is how `useShelves` finds it.
