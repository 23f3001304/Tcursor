# src/editor/timeline/paint/pen.ts

Small canvas helpers.

## FONT

```ts
export const FONT: string
```

## Paint

```ts
export interface Paint { pen; view; tones; tracks; now }
```

What every paint function gets.

## spot

```ts
export function spot(p: Paint, id: TrackId, row = 0): { y: number; h: number } | null
```

A row's place on screen, after scrolling. `null` when the track is not shown.

## roundBox

```ts
export function roundBox(pen: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number): void
```

Starts a rounded path. It is safe for zero or negative widths.

## fade

```ts
export function fade(pen: CanvasRenderingContext2D, y: number, h: number, stops): CanvasGradient
```

A vertical gradient.

## writeIn

```ts
export function writeIn(pen: CanvasRenderingContext2D, text: string, x: number, y: number, max: number): number
```

Cuts text to fit with an ellipsis. Draws nothing when only one character is left. The answer is the width of what was drawn.

## smooth

```ts
export const smooth = (f: number): number
```

Smoothstep from 0 to 1, used for the zoom ramp curve.
