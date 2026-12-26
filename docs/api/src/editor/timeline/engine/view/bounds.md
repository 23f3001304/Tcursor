# src/editor/timeline/engine/view/bounds.ts

Screen rectangles of drawn blocks.

## Box

```ts
export interface Box { l: number; r: number; t: number; b: number }
```

## meets

```ts
export const meets = (p: Box, q: Box): boolean
```

True when two boxes overlap. Touching does not count.

## boxesOf

```ts
export function boxesOf(want: (b: Block) => boolean, live: LiveBlocks, tracks: TrackLayout, view: Viewport): Box[]
```

The visible part of each wanted block, from its animated position. Blocks leaving or off screen are left out.

## boundsOf

```ts
export function boundsOf(ids: ReadonlySet<string>, live: LiveBlocks, tracks: TrackLayout, view: Viewport): Box | null
```

One box around all of them.
