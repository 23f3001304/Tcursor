# src/editor/panels/captions/Doing.tsx

A progress bar with a label and a percentage.

## Doing

```tsx
export function Doing({ label, pct }: { label: string; pct: number }): JSX.Element
```

`pct` is rounded and kept inside 0 to 100.
