# src/editor/timeline/paint/sceneTile.ts

A scene on the film track.

## SPACING

```ts
const SPACING = 26;
```

Between the dots.

## WORD_FROM

```ts
const WORD_FROM = 96;
```

A narrower tile has no room for its word.

## Tile

```ts
interface Tile { x: number; y: number; w: number; h: number }
```

Where it lies.

## sceneTile

```ts
export function sceneTile({ pen, view, tones }: Paint, { x, y, w, h }: Tile): void
```

A tile in the colour of graphics with dots and the word Scene, for it has no pictures of its own. The word stays in the part that can be seen.
