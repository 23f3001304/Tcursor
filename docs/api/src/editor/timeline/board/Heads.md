# src/editor/timeline/board/Heads.tsx

The track names to the left of the timeline.

## Heads

```tsx
export function Heads({ p, line, tracks, off, inner }: {
  p: ShellProps; line: Engine | null; tracks: readonly TrackId[];
  off: ReadonlySet<TrackId>; inner: RefCallback<HTMLDivElement>;
}): JSX.Element
```

Clicking a name makes that the working track, which stays big when space is short. Right click opens `headMenu`. A muted or hidden track shows a button that turns it back on. `placeParts` sets the rows' position and height.

### Used by

- `src/editor/timeline/Timeline.tsx`.
