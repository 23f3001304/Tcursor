# src/editor/timeline/board/Empties.tsx

Buttons on empty tracks that suggest what to put there.

## Empties

```tsx
export function Empties({ p, blocks, tracks, look }: {
  p: ShellProps; blocks: readonly Block[]; tracks: readonly TrackId[]; look: Look;
}): JSX.Element
```

The zoom, captions, layout and effects tracks each offer one action while they are shown and have no block or suggestion. They hide while something is picked, carried or the AI is busy, so they are never in the way.

### Used by

- `src/editor/timeline/Timeline.tsx`.
