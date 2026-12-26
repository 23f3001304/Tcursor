# src/editor/timeline/paint/frame.ts

The ruler, track beds, playhead and other overlays.

## rulerStep

```ts
export const rulerStep = (scale: number): number
```

The first step whose labels are more than 76px apart.

## drawBeds

```ts
export function drawBeds(p: Paint, effectRows: number): void
```

A background for each row. Spare effect rows are fainter.

## drawRuler

```ts
export function drawRuler(p: Paint): void
```

A label that would be cut off at the right edge is skipped.

## drawLine

```ts
export function drawLine(p: Paint, t: number, colour: string, w: number): void
```

A vertical line at a time.

## drawPlayhead

```ts
export function drawPlayhead(p: Paint, t: number): void
```

## drawGhost

```ts
export function drawGhost(p: Paint, span: Span): void
```

The zoom a click would add.

## drawMarquee

```ts
export function drawMarquee(p: Paint, x0: number, y0: number, x1: number, y1: number): void
```

The selection box.

## SWEEP_MS

```ts
export const SWEEP_MS = 900
```

## drawSweep

```ts
export function drawSweep(p: Paint, from: number): void
```

The band of light that crosses the timeline after AI changes.
