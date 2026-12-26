# src/editor/timeline/paint/patches.ts

Draws cuts, speed changes and trimmed ends.

## drawPatch

```ts
export function drawPatch(p: Paint, b: Block, s: Shape, bright: number): void
```

Cuts and trims are dark with diagonal hatching, speed is green with chevrons. The text is kept in the visible part of a wide patch.

### Used by

- `blocks.ts`, `film.ts`.
