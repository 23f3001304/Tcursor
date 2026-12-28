# src/editor/timeline/engine/pointer/hit.ts

What is under a point, and where a new block would go.

## Part

```ts
export type Part = "move" | "l" | "r"
```

## Hit

```ts
export interface Hit { block: Block; part: Part }
```

## Scene

```ts
export interface Scene { view: Viewport; tracks: TrackLayout; blocks: readonly Block[] }
```

The part of the engine these functions need, so tests can build one.

## NEW_ZOOM

```ts
export const NEW_ZOOM: { want: 3000; least: 800; px: 24 }
```

Length wanted for a clicked zoom, the shortest allowed, and the smallest width on screen.

## trackAt

```ts
export function trackAt(scene: Scene, y: number): TrackBox | null
```

`null` on the ruler or between tracks.

## hitAt

```ts
export function hitAt(scene: Scene, x: number, y: number): Hit | null
```

Trim handles win over the film under them. Later blocks win over earlier ones. Blocks under 14px wide have no edge grips, only move. A short sound can be taken where it is drawn, which is wider than its time.

## emptySpot

```ts
export function emptySpot(scene: Scene, x: number, y: number): Span | null
```

The zoom a click on empty zoom track would add, centred on the pointer and fitted into the gap. `null` elsewhere or when the gap is too short.

## dropSpot

```ts
export function dropSpot(scene: Scene, thing: Block, row: number, at: number): (Span & { row: number }) | null
```

Where a dragged card lands. Layered things and layouts keep the time and find a free row. Others move aside to a gap on their row. Music takes the free stretch under the pointer, or the place of the music there (`musicSpot`).

### Behaviours

`hit.test.ts`: effects stack under what is there; a layout goes on top of the full one; length is kept at the end of the video; a cut moves beside another.
