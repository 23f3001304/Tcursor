# src/editor/timeline/model/pieces.ts

Where a new cut or speed change goes.

## PIECE_MS

```ts
export const PIECE_MS = 4000
```

The default length.

## pieceAt

```ts
export function pieceAt(kind: "cut" | "speed", blocks: readonly Block[], at: number, dur: number): Span | string | null
```

Returns the id of the one already there, else a span from `at` up to the next one. Near the end it reaches backwards. `null` when under 400ms is free.

### Behaviours

`pieces.test.ts`.
