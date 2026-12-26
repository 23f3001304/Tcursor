# src/editor/inspectors/parts/Times.tsx

The Start and End fields at the end of a page's Fine-tune.

## Times

```tsx
export function Times({ s, e, room, onStart, onEnd }: Span & {
  room: Span | null;
  onStart: (ms: number) => void;
  onEnd: (ms: number) => void;
}): JSX.Element | null
```

A typed time is moved to the nearest one that fits: inside `room`, and at least `MIN_LEN` (0.3 s) from the other end, the same rules a drag on the timeline follows. A thing that is already shorter keeps its length as the minimum. Nothing is sent when the time does not change. Returns `null` without `room`.
