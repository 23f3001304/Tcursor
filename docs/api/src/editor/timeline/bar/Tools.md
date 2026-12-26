# src/editor/timeline/bar/Tools.tsx

The row above the tracks: Add, the ask field, the deck and the zoom control.

## Tools

```tsx
export function Tools({ p, blocks, line, look }: {
  p: ShellProps; blocks: readonly Block[]; line: Engine | null; look: Look;
}): JSX.Element
```

### Used by

- `src/editor/timeline/Timeline.tsx`.
