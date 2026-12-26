# src/editor/motion/graph/graphModel.ts

The picture behind `MotionGraph`, as numbers: one region's way in, hold and way out in pixels. It has no DOM, so `graphModel.test.ts` can pin it.

Every sample runs through the evaluator that the preview and the export use (`ease`, or `evalKeys` for a parsed curve), so the drawing cannot show a movement the video would not have.

**The hold is not to scale.** A zoom of eight seconds with a way in of 0.4 seconds would leave the interesting part a few pixels wide. `shownMs` caps the drawn length, so the ways in and out always take at least 62% of the width. The two ends stay to scale with each other.

## Lane

```ts
export type Lane = "zoom" | "layout" | "cam" | "text"
```

What is drawn. It sets the colour and the rest value (`baseOf`).

## RampSpec

```ts
export interface RampSpec { easing: string; durMs: number }
```

One end: its curve and its length.

## GraphInput

```ts
export interface GraphInput { lane; startMs; endMs; rampIn; rampOut; peak; prev?; next? }
```

- `startMs`, `endMs`: the region. A camera move has no span, so its page passes the move before it (`cameraMoveModel.md`).
- `rampOut`: `null` for a camera move, which goes to a place and stays.
- `peak`: the amount of a zoom, 1 for the rest.
- `prev`, `next`: the neighbours, drawn faint in the margins.

## GraphKey

```ts
export interface GraphKey { i; x; y; inX; inY; outX; outY; mode }
```

A point and its two handles in pixels. `i` is its index in the curve, which edits are addressed by.

## GraphRamp

```ts
export interface GraphRamp { which; x0; x1; path; keys; editable }
```

One end: its left and right edge, its line, and its points. `keys` is `null` until the easing is a `keys(...)` curve. `editable` is `false` only for a spring, which has no points.

## GraphModel

```ts
export interface GraphModel { width; height; plot; pxPerMs; restY; peakY; ramps; hold; area; ghosts }
```

The whole drawing. `pxPerMs` with `restY` and `peakY` are the two scales, and `graphCoords.ts` reads them for every mapping in both directions. `area` is the filled shape under the curve, `ghosts` the neighbours' lines.

## GRAPH_W

`320`. The width used until the svg has been measured. After that the model is built at the real width, so lines and rings keep their thickness.

## GRAPH_H

`112`. The height, in the model and on screen.

## GHOST_PX

`14`. The margin on each side, where the neighbours are drawn and a point at the very end still has room.

## baseOf

```ts
export const baseOf = (lane: Lane) => number
```

The value at rest: 1 for a zoom (the picture at its own size), 0 for the rest.

## shownMs

```ts
export function shownMs(input: GraphInput): number
```

How many milliseconds the width stands for: the region's length, or 1.6 times both ends together when that is shorter. `useGraphDrag` freezes this number for the length of a drag. Without that, the scale would change under the pointer as an end gets longer.

## buildGraph

```ts
export function buildGraph(input, width = GRAPH_W, height = GRAPH_H, shown = shownMs(input)): GraphModel
```

Builds the drawing. The value range comes from the samples, so a curve that overshoots gets room instead of being cut off.
