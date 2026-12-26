# src/editor/timeline/bar/Deck.tsx

Play controls and the clock in the middle of the tool row.

## Deck

```tsx
export function Deck({ p, blocks }: { p: ShellProps; blocks: readonly Block[] }): JSX.Element
```

Previous and Next jump between edit points (`nextStop`). The clock shows time in the finished video, after cuts and speed changes, not time in the recording.

### Used by

- `src/editor/timeline/bar/Tools.tsx`.
