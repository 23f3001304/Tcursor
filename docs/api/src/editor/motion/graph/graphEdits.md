# src/editor/motion/graph/graphEdits.ts

The edits a drag or a key press makes to a curve, as functions from one curve to the next. `useGraphDrag.ts` is the only caller.

## GraphPatch

```ts
export interface GraphPatch { easing?; easing_out?; inMs?; outMs? }
```

What an edit changes. Each page maps it to the names of its own op.

## MIN_RAMP_MS

`0`. An end may be instant.

## NUDGE

`0.01`. One arrow key press, as a share of the end.

## NUDGE_BIG

`0.1`. The same with Shift.

## toKeysInput

Turns both ends into `keys(...)` curves where that is possible, so the points are there before the first drag. A spring stays a spring.

## moveKey

Moves point `i`, kept between its neighbours. The first and last point keep their time.

## moveHandle

Sets one tangent handle of point `i`.

## addKeyAt

Adds a point on the curve at progress `p`. The curve keeps its value there. Returns the same object at `MAX_KEYS` or on top of an existing point.

## removeKey

Removes a point. The first and last stay.

## nudgeKey

One step with the arrow keys.

## retimeIndex

Which point sits against the hold: the last of the way in, the first of the way out. Dragging it sideways changes the length of that end.

## retimeMs

```ts
export function retimeMs(input: GraphInput, ms: number): number
```

A dragged length, kept between 0 and the length of the region, on a whole millisecond.

## withCurve

The input with one end replaced, for the draft that is drawn during a drag.

## patchOf

The patch for that edit.
