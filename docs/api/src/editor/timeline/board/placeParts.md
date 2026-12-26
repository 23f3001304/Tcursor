# src/editor/timeline/board/placeParts.ts

Moves the HTML parts over the canvas to match each drawn frame. It sets styles directly, with no React render.

## Parts

```ts
export interface Parts { tip; peek; quick; over; heads; map; thumb; vbar }
```

Each is an `HTMLDivElement | null`: the drag tip, the frame preview, the Quick bar, the empty track layer, the track names and the scroll bars.

## NO_PARTS

```ts
export const NO_PARTS: Parts
```

All null.

## vbarBox

```ts
export function vbarBox(room: number, tall: number, y: number): { h: number; y: number }
```

Size and position of the up and down thumb, never shorter than 28px.

## placeParts

```ts
export function placeParts(line: Engine, q: Parts): void
```

- The frame preview shows while the ruler is being dragged.
- The Quick bar is placed by `quickSpot` around the picked blocks and remembers its side per pick, so it does not flicker between sides.
- Track names get `data-slim` and `data-tight` when rows are too small for words or buttons.
- The hints on empty tracks start to the right of the playhead when it is near the left edge.
