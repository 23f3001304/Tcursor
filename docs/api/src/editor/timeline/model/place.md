# src/editor/timeline/model/place.ts

Free space, snapping and rows.

## MIN_LEN

```ts
export const MIN_LEN = 300
```

The shortest a block can be resized to.

## Spot

```ts
export interface Spot extends Span { row: number }
```

## neighbours

```ts
export const neighbours = (b: Block, all: readonly Block[], row = b.row): Block[]
```

The blocks `b` may not overlap: same track and row. Layouts and trim ends never block. Clips block only clips.

## room

```ts
export function room(b: Span, others: readonly Span[], dur: number): Span
```

The free stretch around `b`.

## musicSpot

```ts
export function musicSpot(blocks: readonly Block[], dur: number, at: number): Spot
```

Where new music goes. A film has one music at a time: it takes the free stretch around `at`, or the place of the music that is there. A stretch of less than a second is no place.

## fitIn

```ts
export function fitIn(want: number, len: number, others: readonly Span[], dur: number): number | null
```

The start closest to `want` in a gap long enough, or `null`.

## togetherLimits

```ts
export function togetherLimits(group: readonly Block[], all: readonly Block[], dur: number): [number, number]
```

How far a group can move left and right as one. It always allows 0.

## snapTo

```ts
export function snapTo(t: number, marks: readonly number[], near: number): number | null
```

## snapSpan

```ts
export function snapSpan(s: number, e: number, marks: readonly number[], near: number): { by: number; at: number } | null
```

Snaps whichever end is closer to a mark.

## freeRow

```ts
export function freeRow(span: Span, others: readonly Block[], from = 0): number
```

## stacks

```ts
export const stacks = (b: Block): boolean
```

Kinds that may sit over each other on separate rows: layered kinds and layouts.

## rowFor

```ts
export function rowFor(b: Block, all: readonly Block[], span: Span, from: number): number
```

A free row from `from`. A layout gets the row `restack` would give it.

### Behaviours

`place.test.ts`.
