# src/editor/timeline/quick/quickSpot.ts

Chooses where the Quick bar goes.

## Side

```ts
export type Side = "up" | "down" | "right" | "left"
```

## quickSpot

```ts
export function quickSpot(
  pick: Box, size: { w: number; h: number }, others: readonly Box[],
  view: { w: number; h: number }, was: Side | null,
): { x: number; y: number; side: Side }
```

Takes the side that covers the fewest other blocks and fits, trying up, down, right, left. It keeps the previous side while that is as good as any, so it does not jump.

### Behaviours

`quickSpot.test.ts`.
