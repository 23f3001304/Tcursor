# src/editor/motion/graph/graphCoords.ts

The mappings between a curve and its pixels, in both directions, all read from one `GraphModel` so they cannot disagree with the lines that were drawn.

## SAMPLES_PER_RAMP

`64`. Points per end. Enough that a spring stays round at 560px.

## r2

Rounds to two decimals, which keeps the paths short.

## sampleRamp

```ts
export function sampleRamp(spec: RampSpec, k: Keys | null, base: number, peak: number, which: "in" | "out"): number[]
```

The values along one end. The way out runs from `peak` to `base`, because an out curve describes how far it has left.

## graphKeys

```ts
export function graphKeys(k, x0, x1, which, base, peak, yPx): GraphKey[]
```

The points of a parsed curve, with their handles, in pixels.

## rampX

```ts
export const rampX = (m: GraphModel, which: "in" | "out", ms: number) => number
```

Where an end of this length stops: measured from the left for the way in and from the right for the way out.

## rampMs

The inverse of `rampX`: how long an end is when its edge is dragged to `x`.

## progressToY

Progress 0 to 1 as a height. The way out is flipped.

## yToProgress

The inverse of `progressToY`.

## pointAt

```ts
export function pointAt(m: GraphModel, input: GraphInput, ms: number): [number, number] | null
```

The place on the drawn curve for a time in the recording, `null` outside the region. Inside the hold it is spread over the shortened hold, so the dot never jumps.

## clientToPlot

Pointer coordinates as coordinates in the drawing.
